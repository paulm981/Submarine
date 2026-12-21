//! Turning the hosts picked in the import dialog into server rows, in one go.
//!
//! An import from MobaXterm carries more than host, port and user: the
//! session's folder, the saved login it signs in with (`[name]` as the user),
//! its jump host and the key that jump host takes, and the command it runs
//! once logged in. Everything is written in one transaction with one vault
//! save, so a few hundred sessions import in a moment and a failure leaves
//! nothing half done:
//!
//! - folders are created as nested folders, reusing ones that already exist;
//! - each saved login becomes one Login (the Logins rail), reused by name,
//!   with its user name and password left for the user to fill in once;
//! - a single-hop jump host is matched to a server already saved with the
//!   same host, port and user, or saved as a new one with its key, and every
//!   host behind it is linked to it. Submarine jumps through one host only,
//!   so a chain of several is reported and left for the user;
//! - an RDP session becomes an RDP server in its folder, with no saved login;
//! - a FileZilla FTP site becomes an FTP server of its kind, with the
//!   password FileZilla kept unless the page was told to leave it out;
//! - a server already saved with the same name, host, port and folder is
//!   left alone, so importing the same file twice adds nothing.

use crate::{ImportedHost, ImportedTunnel};
use rusqlite::{params, Connection, OptionalExtension};
use std::collections::HashMap;

/// One picked host, with the keys the frontend already put in the vault
/// (`import_ssh_key_file`) for its own key and its jump host's.
#[derive(serde::Deserialize)]
pub(crate) struct ImportRow {
    pub host: ImportedHost,
    #[serde(default)]
    pub key_id: Option<i64>,
    #[serde(default)]
    pub jump_key_id: Option<i64>,
}

#[derive(serde::Serialize, Default, Debug)]
pub(crate) struct ImportReport {
    /// Server rows added.
    pub added: usize,
    /// Rows already saved (same name, host, port and folder), left alone.
    pub already_there: usize,
    pub folders_created: usize,
    /// Logins created for saved-login names; the user fills them in.
    pub logins_created: Vec<String>,
    /// Jump hosts saved as servers of their own.
    pub jump_hosts_created: Vec<String>,
    /// Hosts linked to a jump host.
    pub jump_linked: usize,
    /// Hosts whose jump chain has more than one hop: imported without one.
    pub multi_hop: Vec<String>,
    /// Remote Desktop sessions added as RDP servers.
    pub rdp_added: usize,
    /// Remote Desktop sessions left out, with why ("name: reason").
    pub rdp_skipped: Vec<String>,
    /// A proxy or port forwards a server came without, with why ("name:
    /// reason"): a kind Submarine has none of, or one that doesn't fit.
    pub left_out: Vec<String>,
    /// Host keys the source trusts (Termius's), now trusted for a server
    /// that had none on file.
    pub host_keys_trusted: usize,
}

/// At most this many host keys come in with one server (the original
/// project's limit), each at most this long.
static MAX_IMPORTED_HOST_KEYS: usize = 64;
static MAX_HOST_KEY_LINE: usize = 16 * 1024;

/// The host keys the source trusts for a new SSH server ("type base64",
/// Termius's known hosts, #351). They answer the first-time question, as
/// ~/.ssh/known_hosts does (trust_policy.rs): only when nothing is on file
/// for the host and port. A key on file is never replaced or joined, so the
/// changed-key warning still stands (the original project's #457 rule).
/// Lines that aren't a plain public key (a certificate, a typo) are left
/// out, and said so.
fn add_host_keys(conn: &Connection, host: &str, port: u16, h: &ImportedHost, report: &mut ImportReport) -> rusqlite::Result<()> {
    let Some(lines) = h.host_keys.as_deref().filter(|l| !l.is_empty()) else {
        return Ok(());
    };
    let name = h.host_alias.trim();
    if lines.len() > MAX_IMPORTED_HOST_KEYS || lines.iter().any(|l| l.len() > MAX_HOST_KEY_LINE) {
        report.left_out.push(format!("{name}: the host keys it came with, which don't fit"));
        return Ok(());
    }
    let mut found: Vec<(String, String)> = Vec::new();
    let mut unread = 0;
    for line in lines {
        let Ok(key) = ssh_key::PublicKey::from_openssh(line.trim()) else {
            unread += 1;
            continue;
        };
        let entry = (crate::ssh_manager::host_key_fingerprint(&key), key.algorithm().as_str().to_string());
        if !found.contains(&entry) {
            found.push(entry);
        }
    }
    if unread > 0 {
        report.left_out.push(format!("{name}: {unread} host key{} Submarine can't read", if unread == 1 { "" } else { "s" }));
    }
    let on_file: bool = conn.query_row("SELECT EXISTS(SELECT 1 FROM known_hosts WHERE host = ?1 AND port = ?2)", params![host, port], |r| r.get(0))?;
    if found.is_empty() || on_file {
        return Ok(());
    }
    for (fingerprint, key_type) in &found {
        conn.execute("INSERT INTO known_hosts (host, port, fingerprint, key_type) VALUES (?1, ?2, ?3, ?4)", params![host, port, fingerprint, key_type])?;
    }
    report.host_keys_trusted += found.len();
    Ok(())
}

/// At most this many port forwards come in with one server.
static MAX_IMPORTED_TUNNELS: usize = 64;
/// And at most this long, each side of one.
static MAX_TUNNEL_SIDE: usize = 300;

/// An imported server's port forwards as its `tunnels` column keeps them,
/// stopped (#351). They come from another app's data through the page, so
/// one that doesn't fit leaves them all out, with why: never repaired.
fn imported_tunnels(id: i64, list: &[ImportedTunnel]) -> Result<String, String> {
    if list.len() > MAX_IMPORTED_TUNNELS {
        return Err(format!("{} port forwards, more than {MAX_IMPORTED_TUNNELS}", list.len()));
    }
    let mut out = Vec::with_capacity(list.len());
    for (i, t) in list.iter().enumerate() {
        if !tunnel_fits(t) {
            return Err("a port forward Submarine can't read".into());
        }
        let mut rule = serde_json::json!({
            "rid": format!("t-import-{id}-{i}"),
            "type": t.kind,
            "local": t.local.trim(),
            "remote": t.remote.trim(),
            "stopped": true,
        });
        if let Some(name) = crate::tunnel::clean_name(t.name.as_deref()) {
            rule["name"] = name.into();
        }
        out.push(rule);
    }
    serde_json::to_string(&out).map_err(|e| e.to_string())
}

/// One forward's sides read as starting it would read them (tunnel.rs): the
/// side that listens a port or an address and port, the other a host and
/// port. "D" has only the first.
fn tunnel_fits(t: &ImportedTunnel) -> bool {
    let (local, remote) = (t.local.trim(), t.remote.trim());
    let plain = |v: &str| v.len() <= MAX_TUNNEL_SIDE && !v.chars().any(char::is_control);
    let port = |v: &str| v.parse::<u16>().is_ok_and(|p| p > 0);
    let host_port = |v: &str| v.rsplit_once(':').is_some_and(|(h, p)| !h.is_empty() && port(p));
    let listen = |v: &str| port(v) || v.parse::<std::net::SocketAddr>().is_ok();
    plain(local)
        && plain(remote)
        && match t.kind.as_str() {
            "D" => listen(local),
            "L" => listen(local) && host_port(remote),
            "R" => (port(local) || host_port(local)) && host_port(remote),
            _ => false,
        }
}

/// What the report names a proxy kind by: short, and in one line.
fn kind_label(kind: &str) -> String {
    kind.chars().filter(|c| !c.is_control()).take(20).collect::<String>().to_uppercase()
}

/// A server's proxy and port forwards, once it's in: checked as the server
/// form's would be (`dial::Proxy::of_row`), and left out with why when they
/// don't fit.
fn add_proxy_and_tunnels(conn: &Connection, id: i64, h: &ImportedHost, report: &mut ImportReport) -> rusqlite::Result<()> {
    let name = h.host_alias.trim();
    if let Some(kind) = h.proxy_left_out.as_deref() {
        report.left_out.push(format!("{name}: a {} proxy, which Submarine has none of", kind_label(kind)));
    }
    if let Some(p) = &h.proxy {
        match crate::dial::Proxy::of_row(Some(&p.kind), Some(&p.host), Some(i64::from(p.port))) {
            // Saved as it was read, so what's kept is what was checked.
            Ok(Some(px)) => {
                conn.execute(
                    "UPDATE servers SET proxy_type = ?1, proxy_host = ?2, proxy_port = ?3 WHERE id = ?4",
                    params![px.kind.saved(), px.host, px.port, id],
                )?;
            }
            Ok(None) => report.left_out.push(format!("{name}: a {} proxy, which Submarine has none of", kind_label(&p.kind))),
            Err(why) => report.left_out.push(format!("{name}: {why}")),
        }
    }
    // Port forwards are an SSH server's only.
    if let Some(list) = h.tunnels.as_deref().filter(|l| !l.is_empty() && h.protocol.is_none() && !h.telnet) {
        match imported_tunnels(id, list) {
            Ok(json) => {
                conn.execute("UPDATE servers SET tunnels = ?1 WHERE id = ?2", params![json, id])?;
            }
            Err(why) => report.left_out.push(format!("{name}: {why}")),
        }
    }
    Ok(())
}

/// `[user@]host[:port]`, with `[v6]:port` for IPv6 literals, and OpenSSH's
/// `ssh://[user@]host[:port]` form.
fn parse_hop(hop: &str) -> Option<(String, String, u16)> {
    let hop = hop.trim();
    let hop = hop.strip_prefix("ssh://").unwrap_or(hop).trim_end_matches('/');
    let (user, rest) = match hop.rsplit_once('@') {
        Some((u, r)) => (u.trim().to_string(), r.trim()),
        None => (String::new(), hop),
    };
    let (host, port) = if let Some(v6) = rest.strip_prefix('[') {
        let (h, tail) = v6.split_once(']')?;
        let port = tail.strip_prefix(':').map(|p| p.parse::<u16>().ok()).unwrap_or(Some(22))?;
        (h.to_string(), port)
    } else {
        match rest.rsplit_once(':') {
            Some((h, p)) if !h.contains(':') => (h.to_string(), p.parse::<u16>().ok()?),
            _ => (rest.to_string(), 22),
        }
    };
    (!host.is_empty()).then_some((user, host, port))
}

fn short_host(host: &str) -> &str {
    if host.parse::<std::net::IpAddr>().is_ok() {
        host
    } else {
        host.split('.').next().unwrap_or(host)
    }
}

/// Folder path → id, creating what's missing. Matching is case-insensitive,
/// as MobaXterm's own folder names are.
struct Folders {
    by_parent_name: HashMap<(Option<i64>, String), i64>,
    created: usize,
}

impl Folders {
    fn load(conn: &Connection) -> rusqlite::Result<Self> {
        let mut stmt = conn.prepare("SELECT id, name, parent_id FROM folders")?;
        let rows = stmt.query_map([], |r| {
            Ok((r.get::<_, i64>(0)?, r.get::<_, Option<String>>(1)?, r.get::<_, Option<i64>>(2)?))
        })?;
        let mut by_parent_name = HashMap::new();
        for row in rows {
            let (id, name, parent) = row?;
            by_parent_name.entry((parent, name.unwrap_or_default().trim().to_lowercase())).or_insert(id);
        }
        Ok(Folders { by_parent_name, created: 0 })
    }

    fn resolve(&mut self, conn: &Connection, path: &[String]) -> rusqlite::Result<Option<i64>> {
        let mut parent: Option<i64> = None;
        for segment in path.iter().map(|s| s.trim()).filter(|s| !s.is_empty()) {
            let key = (parent, segment.to_lowercase());
            let id = match self.by_parent_name.get(&key) {
                Some(id) => *id,
                None => {
                    conn.execute("INSERT INTO folders (name, parent_id) VALUES (?1, ?2)", params![segment, parent])?;
                    let id = conn.last_insert_rowid();
                    self.by_parent_name.insert(key, id);
                    self.created += 1;
                    id
                }
            };
            parent = Some(id);
        }
        Ok(parent)
    }
}

fn login_id(conn: &Connection, logins: &mut HashMap<String, i64>, name: &str, report: &mut ImportReport) -> rusqlite::Result<i64> {
    let key = name.trim().to_lowercase();
    if let Some(id) = logins.get(&key) {
        return Ok(*id);
    }
    conn.execute(
        "INSERT INTO credentials (name, auth_type, username, password, key_id) VALUES (?1, 'password', '', NULL, NULL)",
        params![name.trim()],
    )?;
    let id = conn.last_insert_rowid();
    logins.insert(key, id);
    report.logins_created.push(name.trim().to_string());
    Ok(id)
}

/// What's already saved, read once so each picked row is checked in memory.
/// With the tables read again for every row, 10,000 rows took seconds, with
/// the vault locked all the while.
struct Saved {
    /// (name, host, port, folder) → id, for "already saved".
    servers: HashMap<SavedKey, i64>,
    /// The highest `position` in each folder (None: the top level).
    max_position: HashMap<Option<i64>, i64>,
}

/// Matches what `name = ? AND host = ? AND port = ? AND folder_id IS ?` did.
type SavedKey = (Option<String>, Option<String>, Option<i64>, Option<i64>);

fn saved_key(name: &str, host: &str, port: u16, folder_id: Option<i64>) -> SavedKey {
    (Some(name.to_string()), Some(host.to_string()), Some(port as i64), folder_id)
}

impl Saved {
    fn load(conn: &Connection) -> rusqlite::Result<Self> {
        let key = |r: &rusqlite::Row| -> rusqlite::Result<SavedKey> {
            Ok((r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?))
        };
        let mut servers = HashMap::new();
        let mut max_position: HashMap<Option<i64>, i64> = HashMap::new();
        let mut stmt = conn.prepare("SELECT id, name, host, port, folder_id, position FROM servers ORDER BY id")?;
        let rows = stmt.query_map([], |r| Ok((r.get::<_, i64>(0)?, key(r)?, r.get::<_, i64>(5)?)))?;
        for row in rows {
            let (id, k, position) = row?;
            let max = max_position.entry(k.3).or_insert(position);
            *max = (*max).max(position);
            servers.entry(k).or_insert(id);
        }
        Ok(Saved { servers, max_position })
    }

    /// The position for a row added at the bottom of `folder_id`.
    fn next_position(&mut self, folder_id: Option<i64>) -> i64 {
        let next = self.max_position.get(&folder_id).map_or(0, |m| m + 1);
        self.max_position.insert(folder_id, next);
        next
    }
}

#[allow(clippy::too_many_arguments)]
fn insert_server(
    conn: &Connection,
    saved: &mut Saved,
    name: &str,
    host: &str,
    port: u16,
    username: &str,
    credential_id: Option<i64>,
    key_id: Option<i64>,
    folder_id: Option<i64>,
    run_on_connect: &str,
    protocol: Option<&str>,
    password: Option<&str>,
) -> rusqlite::Result<i64> {
    // Its own key wins over a Login; then add_server's rule decides which
    // fields the row keeps (normalize_server_identity).
    let auth_type = match (key_id, credential_id) {
        (Some(_), _) => "custom_key",
        (None, Some(_)) => "vault",
        (None, None) => "custom_pass",
    };
    let (username, password, key_id, credential_id) = crate::normalize_server_identity(
        auth_type,
        Some(username.to_string()),
        password.map(str::to_string),
        key_id.map(|k| k as i32),
        credential_id.map(|c| c as i32),
    );
    // To the bottom of its folder, as add_server does.
    let position = saved.next_position(folder_id);
    conn.execute(
        "INSERT INTO servers (name, host, port, username, password, credential_id, folder_id, proxy_type, proxy_host, proxy_port, tunnels, auth_type, key_id, autostart, mirrors, color, notes, run_on_connect, position, protocol)
         VALUES (?1, ?2, ?3, ?4, ?12, ?5, ?6, 'none', '', 1080, '[]', ?7, ?8, 0, '[]', NULL, '', ?9, ?10, ?11)",
        params![name, host, port, username, credential_id, folder_id, auth_type, key_id, run_on_connect, position, protocol, password],
    )?;
    let id = conn.last_insert_rowid();
    saved.servers.entry(saved_key(name, host, port, folder_id)).or_insert(id);
    Ok(id)
}

/// Write `rows` into the open vault. The caller runs it in a transaction and
/// saves the vault afterwards.
pub(crate) fn import_rows(conn: &Connection, rows: &[ImportRow]) -> Result<ImportReport, String> {
    let db = |e: rusqlite::Error| format!("[DATABASE] IMPORT_FAILED: {}", e);
    let mut report = ImportReport::default();
    let mut folders = Folders::load(conn).map_err(db)?;
    let mut saved = Saved::load(conn).map_err(db)?;
    let mut logins: HashMap<String, i64> = {
        let mut stmt = conn.prepare("SELECT id, name FROM credentials").map_err(db)?;
        let rows = stmt
            .query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, Option<String>>(1)?)))
            .map_err(db)?;
        let mut m = HashMap::new();
        for row in rows {
            let (id, name) = row.map_err(db)?;
            m.entry(name.unwrap_or_default().trim().to_lowercase()).or_insert(id);
        }
        m
    };

    // Rows added here, by import key, for jump hosts named by alias
    // (an ssh_config `ProxyJump bastion` naming another Host block).
    let mut by_alias: HashMap<String, i64> = HashMap::new();
    let mut pending_jumps: Vec<(i64, &ImportRow)> = Vec::new();

    for row in rows {
        let h = &row.host;
        let name = h.host_alias.trim();
        let host = if h.hostname.trim().is_empty() { name } else { h.hostname.trim() };
        // An FTP site from FileZilla's list (set_server_protocol's kinds).
        let ftp = match h.protocol.as_deref() {
            // A Termius CSV says telnet this way.
            None | Some("telnet") => None,
            Some(p @ ("ftp" | "ftps" | "ftps-implicit")) => Some(p),
            Some(other) => return Err(format!("[DATABASE] SERVER_PROTOCOL_UNKNOWN: {other}")),
        };
        let usual = match ftp {
            Some("ftps-implicit") => crate::ftp::IMPLICIT_PORT,
            Some(_) => crate::ftp::DEFAULT_PORT,
            None => 22,
        };
        let port = if h.port == 0 { usual } else { h.port };
        let folder_id = folders.resolve(conn, h.folder.as_deref().unwrap_or_default()).map_err(db)?;

        if h.rdp {
            if saved.servers.contains_key(&saved_key(name, host, port, folder_id)) {
                report.already_there += 1;
                continue;
            }
            // A host or user name an RDP app can't take is reported; a
            // database error still fails the import.
            let user = h.user.trim();
            if let Err(why) = crate::rdp::check_host(host).and_then(|_| crate::rdp::check_user(user)) {
                report.rdp_skipped.push(format!("{}: {}", name, why));
                continue;
            }
            // Its saved login, if MobaXterm had one, isn't brought along: a
            // MobaXterm login is often shared by many servers, and its
            // password never goes to the Remote Desktop app (FORK.md, E2).
            // The app asks, and can remember it.
            insert_server(conn, &mut saved, name, host, port, user, None, None, folder_id, "", Some("rdp"), None).map_err(db)?;
            report.rdp_added += 1;
            continue;
        }

        if let Some(&id) = saved.servers.get(&saved_key(name, host, port, folder_id)) {
            report.already_there += 1;
            by_alias.entry(name.to_lowercase()).or_insert(id);
            continue;
        }

        // A server with its own key signs in with that (insert_server), so its
        // saved login would be a Login nothing uses.
        let credential_id = match h.credential.as_deref().map(str::trim).filter(|c| !c.is_empty() && row.key_id.is_none()) {
            Some(c) => Some(login_id(conn, &mut logins, c, &mut report).map_err(db)?),
            None => None,
        };
        let run = h.run_on_connect.as_deref().map(str::trim).unwrap_or("");
        let telnet = h.telnet || h.protocol.as_deref() == Some("telnet");
        let protocol = if telnet { Some("telnet") } else { ftp };
        let password = h.password.as_deref().filter(|p| !p.is_empty());
        let id = insert_server(conn, &mut saved, name, host, port, &h.user, credential_id, row.key_id, folder_id, run, protocol, password)
            .map_err(db)?;
        add_proxy_and_tunnels(conn, id, h, &mut report).map_err(db)?;
        if protocol.is_none() {
            add_host_keys(conn, host, port, h, &mut report).map_err(db)?;
        }
        report.added += 1;
        by_alias.entry(name.to_lowercase()).or_insert(id);
        // `none` is OpenSSH's "no jump host", e.g. to override a wildcard block.
        if h.proxy_jump.as_deref().map(str::trim).is_some_and(|j| !j.is_empty() && !j.eq_ignore_ascii_case("none")) {
            pending_jumps.push((id, row));
        }
    }

    // Jump hosts, once every picked host is in, so one can name another.
    let mut created_jumps: HashMap<(String, u16, String), i64> = HashMap::new();
    for (id, row) in pending_jumps {
        let spec = row.host.proxy_jump.as_deref().unwrap_or("").trim();
        let hops: Vec<&str> = spec.split(',').map(str::trim).filter(|s| !s.is_empty()).collect();
        if hops.len() != 1 {
            report.multi_hop.push(row.host.host_alias.trim().to_string());
            continue;
        }
        let Some((user, host, port)) = parse_hop(hops[0]) else {
            report.multi_hop.push(row.host.host_alias.trim().to_string());
            continue;
        };

        let alias_hit = (user.is_empty() && !hops[0].contains(':'))
            .then(|| by_alias.get(&host.to_lowercase()).copied())
            .flatten()
            .filter(|j| *j != id);
        let key = (host.to_lowercase(), port, user.clone());
        let jump_id = if let Some(j) = alias_hit {
            j
        } else if let Some(j) = created_jumps.get(&key) {
            *j
        } else {
            // A server already saved for this host, port and user (any user
            // when the hop names none), not signing in with a Login unless no
            // user is asked for.
            let found: Option<i64> = conn
                .query_row(
                    "SELECT id FROM servers
                     WHERE lower(host) = lower(?1) AND port = ?2 AND id != ?3
                       AND (?4 = '' OR username = ?4)
                     ORDER BY jump_host_id IS NOT NULL, id LIMIT 1",
                    params![host, port, id, user],
                    |r| r.get(0),
                )
                .optional()
                .map_err(db)?;
            let j = match found {
                Some(j) => j,
                None => {
                    let name = format!("{} (jump host)", short_host(&host));
                    let login = match row.host.jump_credential.as_deref().map(str::trim).filter(|c| !c.is_empty() && row.jump_key_id.is_none()) {
                        Some(c) => Some(login_id(conn, &mut logins, c, &mut report).map_err(db)?),
                        None => None,
                    };
                    let j = insert_server(conn, &mut saved, &name, &host, port, &user, login, row.jump_key_id, None, "", None, None).map_err(db)?;
                    report.jump_hosts_created.push(name);
                    j
                }
            };
            created_jumps.insert(key, j);
            j
        };
        conn.execute("UPDATE servers SET jump_host_id = ?1 WHERE id = ?2", params![jump_id, id]).map_err(db)?;
        report.jump_linked += 1;
    }

    report.folders_created = folders.created;
    Ok(report)
}

/// Exports bigger than this aren't session lists (MobaXterm's for a few
/// hundred sessions is about 100 KB).
const MAX_EXPORT_BYTES: u64 = 16 * 1024 * 1024;

/// Pick a session export (MobaXterm `.mxtsessions`, PuTTY `.reg`, JSON) in a
/// native dialog and hand back its text for `parse_client_import`, as if it
/// had been pasted. `None` when the dialog is cancelled.
#[tauri::command]
pub async fn pick_client_import_file() -> Result<Option<String>, String> {
    #[cfg(target_os = "android")]
    {
        Err("Choosing a file isn't available on Android — paste the export instead.".into())
    }
    #[cfg(not(target_os = "android"))]
    {
        let Some(path) = rfd::FileDialog::new()
            .set_title("Choose a session export")
            .add_filter("Session exports", &["mxtsessions", "reg", "json", "txt"])
            .add_filter("All files", &["*"])
            .pick_file()
        else {
            return Ok(None);
        };
        read_export(&path).map(Some)
    }
}

/// A session export's text, from the file the user picked: a plain file,
/// read no further than the cap. A pipe or a device reports no useful size,
/// and opening a pipe waits for a writer.
#[cfg(not(target_os = "android"))]
fn read_export(path: &std::path::Path) -> Result<String, String> {
    use std::io::Read;
    if !std::fs::metadata(path).map_err(|e| format!("[FILE] IMPORT_OPEN_FAILED: {}", e))?.is_file() {
        return Err("That isn't a file.".into());
    }
    let file = std::fs::File::open(path).map_err(|e| format!("[FILE] IMPORT_OPEN_FAILED: {}", e))?;
    let mut bytes = Vec::new();
    file.take(MAX_EXPORT_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| format!("[FILE] IMPORT_READ_FAILED: {}", e))?;
    if bytes.len() as u64 > MAX_EXPORT_BYTES {
        return Err("That file is too big to be a session export.".into());
    }
    Ok(decode_export(&bytes))
}

/// regedit writes `.reg` exports as UTF-16 with a byte-order mark; MobaXterm
/// writes its exports in the Windows code page, which is UTF-8 only when the
/// names are plain ASCII.
fn decode_export(bytes: &[u8]) -> String {
    if let Some(rest) = bytes.strip_prefix(&[0xFF, 0xFE]) {
        return String::from_utf16_lossy(&crate::local_open::utf16le_units(rest));
    }
    let bytes = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(bytes);
    match std::str::from_utf8(bytes) {
        Ok(text) => text.to_string(),
        Err(_) => bytes.iter().map(|&b| windows_1252(b)).collect(),
    }
}

fn windows_1252(b: u8) -> char {
    // 0x80–0x9F are the only bytes where Windows-1252 differs from Latin-1.
    const HIGH: [char; 32] = [
        '€', '\u{81}', '‚', 'ƒ', '„', '…', '†', '‡', 'ˆ', '‰', 'Š', '‹', 'Œ', '\u{8D}', 'Ž', '\u{8F}',
        '\u{90}', '‘', '’', '“', '”', '•', '–', '—', '˜', '™', 'š', '›', 'œ', '\u{9D}', 'ž', 'Ÿ',
    ];
    match b {
        0x80..=0x9F => HIGH[(b - 0x80) as usize],
        _ => b as char,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exports_decode_whatever_wrote_them() {
        // regedit: UTF-16 LE with a byte-order mark.
        let mut reg = vec![0xFF, 0xFE];
        for u in "Windows Registry Editor".encode_utf16() {
            reg.extend_from_slice(&u.to_le_bytes());
        }
        assert_eq!(decode_export(&reg), "Windows Registry Editor");
        // UTF-8, with or without a byte-order mark.
        assert_eq!(decode_export("[Bookmarks]\r\nJürgen=".as_bytes()), "[Bookmarks]\r\nJürgen=");
        assert_eq!(decode_export(b"\xEF\xBB\xBF[Bookmarks]"), "[Bookmarks]");
        // MobaXterm in the Windows code page: é is 0xE9, € is 0x80.
        assert_eq!(decode_export(b"caf\xE9 \x80"), "café €");
    }

    /// A picked export past MAX_EXPORT_BYTES is refused; a folder isn't read
    /// at all (#314). A sparse file: nothing is written. (Not one at the
    /// limit too: reading 16 MiB more slows the tests that run beside it.)
    #[test]
    fn a_picked_export_is_refused_past_its_limit() {
        let dir = std::env::temp_dir().join(format!("sub-export-limit-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let small = dir.join("small.mxtsessions");
        std::fs::write(&small, "[Bookmarks]\r\n").unwrap();
        assert_eq!(read_export(&small).unwrap(), "[Bookmarks]\r\n");
        let over = dir.join("over.mxtsessions");
        std::fs::File::create(&over).unwrap().set_len(MAX_EXPORT_BYTES + 1).unwrap();
        assert!(read_export(&over).unwrap_err().contains("too big"));
        assert_eq!(read_export(&dir).unwrap_err(), "That isn't a file.");
        assert!(read_export(&dir.join("missing")).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn vault() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(
            "CREATE TABLE folders(id INTEGER PRIMARY KEY AUTOINCREMENT, name TEXT, parent_id INTEGER, color TEXT);
             CREATE TABLE ssh_keys(id INTEGER PRIMARY KEY AUTOINCREMENT, name TEXT, public_key TEXT, private_key TEXT, passphrase TEXT);
             CREATE TABLE credentials(id INTEGER PRIMARY KEY AUTOINCREMENT, name TEXT, auth_type TEXT, username TEXT, password TEXT, key_id INTEGER);
             CREATE TABLE known_hosts(host TEXT, port INTEGER, fingerprint TEXT, key_type TEXT);
             CREATE TABLE servers(id INTEGER PRIMARY KEY AUTOINCREMENT, name TEXT, host TEXT, port INTEGER, username TEXT, password TEXT, credential_id INTEGER, folder_id INTEGER, proxy_type TEXT, proxy_host TEXT, proxy_port INTEGER, tunnels TEXT, auth_type TEXT, key_id INTEGER, autostart INTEGER, mirrors TEXT, color TEXT, notes TEXT, run_on_connect TEXT, jump_host_id INTEGER, position INTEGER NOT NULL DEFAULT 0, protocol TEXT);
             INSERT INTO ssh_keys(name, private_key) VALUES ('id_jump', 'k1'), ('own', 'k2');",
        )
        .unwrap();
        conn
    }

    fn row(host: ImportedHost) -> ImportRow {
        ImportRow { host, key_id: None, jump_key_id: None }
    }

    fn forward(kind: &str, local: &str, remote: &str) -> ImportedTunnel {
        ImportedTunnel { kind: kind.into(), local: local.into(), remote: remote.into(), name: None }
    }

    // #351: the host keys Termius trusts answer the first-time question for a
    // new SSH server, and never join or replace a key already on file.
    #[test]
    fn host_keys_come_in_only_where_none_is_on_file() {
        let conn = vault();
        static A: &str = "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIDUtueMG6aRvJ5KvL2MdRTSJvjovFlJSkevE6M2STKJo";
        static B: &str = "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIHFHPFJKyc0TAuW8iwfcDFdkKSSF3M0FoEA+TVdiplcC";
        conn.execute("INSERT INTO known_hosts VALUES ('old.example', 22, 'SHA256:mine', 'ssh-ed25519')", []).unwrap();
        let with = |alias: &str, host: &str, keys: Vec<String>, protocol: Option<&str>| {
            row(ImportedHost { host_alias: alias.into(), hostname: host.into(), host_keys: Some(keys), protocol: protocol.map(Into::into), ..Default::default() })
        };
        let rows = [
            with("new", "new.example", vec![A.into(), A.into(), "ssh-ed25519 not-base64".into()], None),
            with("old", "old.example", vec![B.into()], None),
            with("switch", "switch.example", vec![B.into()], Some("telnet")),
            with("many", "many.example", vec![A.into(); MAX_IMPORTED_HOST_KEYS + 1], None),
        ];
        let r = import_rows(&conn, &rows).unwrap();
        assert_eq!(r.host_keys_trusted, 1, "the same key once");
        let on_file = |host: &str| -> Vec<String> {
            let mut st = conn.prepare("SELECT fingerprint FROM known_hosts WHERE host = ?1 ORDER BY fingerprint").unwrap();
            st.query_map([host], |r| r.get(0)).unwrap().map(Result::unwrap).collect()
        };
        let a = crate::ssh_manager::host_key_fingerprint(&ssh_key::PublicKey::from_openssh(A).unwrap());
        assert_eq!(on_file("new.example"), vec![a]);
        assert_eq!(on_file("old.example"), vec!["SHA256:mine".to_string()], "a key on file stays alone");
        assert!(on_file("switch.example").is_empty() && on_file("many.example").is_empty());
        assert!(r.left_out.iter().any(|l| l == "new: 1 host key Submarine can't read"), "{:?}", r.left_out);
        assert!(r.left_out.iter().any(|l| l.starts_with("many: the host keys")), "{:?}", r.left_out);
    }

    // #351: a forward's sides are read as starting it reads them.
    #[test]
    fn a_forward_fits_only_as_it_would_start() {
        for (kind, local, remote) in [("L", "8080", "db:5432"), ("L", "0.0.0.0:8080", "db:5432"), ("D", "[::1]:1080", ""), ("R", "9000", "localhost:3000"), ("R", "0.0.0.0:9000", "web:80")] {
            assert!(tunnel_fits(&forward(kind, local, remote)), "{kind} {local} {remote}");
        }
        for (kind, local, remote) in [("L", "abc", "db:5432"), ("L", "8080", "db"), ("L", "8080", ":5432"), ("L", "0", "db:1"), ("D", "70000", ""), ("R", "x", "a:1"), ("X", "1", "a:1"), ("L", "8080", "db\u{7}:5432"), ("L", &"9".repeat(MAX_TUNNEL_SIDE + 1), "db:1")] {
            assert!(!tunnel_fits(&forward(kind, local, remote)), "{kind} {local} {remote}");
        }
    }

    // #351: a Termius host's proxy and port forwards come in with it, checked
    // as the server form's are; what doesn't fit is left out and said so.
    #[test]
    fn a_proxy_and_port_forwards_come_in_checked() {
        let conn = vault();
        let proxy = |kind: &str, host: &str| crate::ImportedProxy { kind: kind.into(), host: host.into(), port: 1080 };
        let mut named = forward("L", "8080", "db:5432");
        named.name = Some("Database".into());
        let rows = [
            row(ImportedHost {
                host_alias: "web".into(),
                hostname: "web.example".into(),
                // Saved as it was read: trimmed.
                proxy: Some(proxy(" socks5 ", " gate.example")),
                tunnels: Some(vec![named, forward("D", "1081", "")]),
                ..Default::default()
            }),
            row(ImportedHost {
                host_alias: "old".into(),
                hostname: "old.example".into(),
                proxy_left_out: Some("socks4".into()),
                tunnels: Some(vec![forward("X", "1", "2")]),
                ..Default::default()
            }),
            row(ImportedHost { host_alias: "bad".into(), hostname: "bad.example".into(), proxy: Some(proxy("http", "a b")), ..Default::default() }),
            row(ImportedHost {
                host_alias: "many".into(),
                hostname: "many.example".into(),
                tunnels: Some((0..=MAX_IMPORTED_TUNNELS).map(|i| forward("D", &(2000 + i).to_string(), "")).collect()),
                ..Default::default()
            }),
            // A Termius CSV says telnet in `protocol`: no forwards for it.
            row(ImportedHost {
                host_alias: "switch".into(),
                hostname: "switch.example".into(),
                port: 23,
                protocol: Some("telnet".into()),
                tunnels: Some(vec![forward("D", "1082", "")]),
                ..Default::default()
            }),
        ];
        let r = import_rows(&conn, &rows).unwrap();
        assert_eq!(r.added, 5);
        let saved = |name: &str| -> (String, String, i64, String, Option<String>) {
            conn.query_row("SELECT proxy_type, proxy_host, proxy_port, tunnels, protocol FROM servers WHERE name = ?1", [name], |r| {
                Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?))
            })
            .unwrap()
        };
        let (kind, host, port, tunnels, _) = saved("web");
        assert_eq!((kind.as_str(), host.as_str(), port), ("socks5", "gate.example", 1080));
        let tunnels: Vec<crate::tunnel::TunnelSpec> = serde_json::from_str(&tunnels).unwrap();
        assert_eq!(tunnels.len(), 2);
        assert!(tunnels.iter().all(|t| t.stopped), "saved stopped");
        assert_eq!((tunnels[0].kind.as_str(), tunnels[0].remote.as_str(), tunnels[0].name.as_deref()), ("L", "db:5432", Some("Database")));
        for name in ["old", "bad", "many"] {
            let (kind, _, _, tunnels, _) = saved(name);
            assert_eq!((kind.as_str(), tunnels.as_str()), ("none", "[]"), "{name}");
        }
        let (_, _, _, tunnels, protocol) = saved("switch");
        assert_eq!((tunnels.as_str(), protocol.as_deref()), ("[]", Some("telnet")));
        assert_eq!(r.left_out.len(), 4, "{:?}", r.left_out);
        assert!(r.left_out.iter().any(|l| l.starts_with("old: a SOCKS4 proxy")), "{:?}", r.left_out);
        assert!(r.left_out.iter().any(|l| l.starts_with("old: a port forward")), "{:?}", r.left_out);
        assert!(r.left_out.iter().any(|l| l.starts_with("bad: The HTTP proxy")), "{:?}", r.left_out);
        assert!(r.left_out.iter().any(|l| l.starts_with("many: 65 port forwards")), "{:?}", r.left_out);
    }

    #[test]
    fn rdp_sessions_become_rdp_servers_in_their_folder() {
        let conn = vault();
        let rdp = ImportRow {
            host: ImportedHost {
                host_alias: "desk (GUI)".into(),
                hostname: "desk.example".into(),
                port: 3389,
                folder: Some(vec!["Prod".into()]),
                credential: Some("OPS".into()),
                rdp: true,
                ..Default::default()
            },
            key_id: None,
            jump_key_id: None,
        };
        let r = import_rows(&conn, std::slice::from_ref(&rdp)).unwrap();
        assert_eq!((r.rdp_added, r.added), (1, 0));
        assert!(r.logins_created.is_empty(), "no Login for an RDP session");
        let (name, host, port, user, protocol, credential, folder_id): (String, String, i64, Option<String>, String, Option<i64>, i64) = conn
            .query_row("SELECT name, host, port, username, protocol, credential_id, folder_id FROM servers", [], |r| {
                Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?, r.get(6)?))
            })
            .unwrap();
        assert_eq!((name.as_str(), host.as_str(), port, user.as_deref(), protocol.as_str()), ("desk (GUI)", "desk.example", 3389, None, "rdp"));
        assert_eq!(credential, None, "its MobaXterm login isn't brought along");
        let folder: String = conn.query_row("SELECT name FROM folders WHERE id = ?1", [folder_id], |r| r.get(0)).unwrap();
        assert_eq!(folder, "Prod");
        let again = import_rows(&conn, &[rdp]).unwrap();
        assert_eq!((again.rdp_added, again.already_there), (0, 1));
    }

    fn moba(name: &str, folder: &[&str], host: &str, login: Option<&str>, jump: Option<&str>) -> ImportRow {
        ImportRow {
            host: ImportedHost {
                host_alias: name.into(),
                hostname: host.into(),
                port: 22,
                folder: Some(folder.iter().map(|s| s.to_string()).collect()),
                credential: login.map(Into::into),
                run_on_connect: Some("sudo -i".into()),
                proxy_jump: jump.map(Into::into),
                ..Default::default()
            },
            key_id: None,
            jump_key_id: jump.map(|_| 1),
        }
    }

    #[test]
    fn folders_logins_jump_host_and_command_come_across() {
        let conn = vault();
        let rows = vec![
            moba("web1", &["Prod", "East"], "web1.example.net", Some("OPS"), Some("jump@bastion.example.net")),
            moba("web2", &["Prod", "East"], "web2.example.net", Some("OPS"), Some("jump@bastion.example.net")),
            moba("db1", &["Prod", "West"], "db1.example.net", Some("ops"), Some("jump@bastion.example.net:22")),
            moba("vm", &[], "10.0.0.5", None, None),
        ];
        let r = import_rows(&conn, &rows).unwrap();
        assert_eq!(r.added, 4);
        assert_eq!(r.folders_created, 3, "Prod, its East and West");
        assert_eq!(r.logins_created, vec!["OPS"], "one Login, matched case-insensitively");
        assert_eq!(r.jump_hosts_created, vec!["bastion (jump host)"]);
        assert_eq!(r.jump_linked, 3);

        let (jid, juser, jauth, jkey): (i64, String, String, i64) = conn
            .query_row("SELECT id, username, auth_type, key_id FROM servers WHERE name = 'bastion (jump host)'", [], |r| {
                Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))
            })
            .unwrap();
        assert_eq!((juser.as_str(), jauth.as_str(), jkey), ("jump", "custom_key", 1));

        let (auth, cred, user, run, jump, folder): (String, Option<i64>, Option<String>, String, Option<i64>, String) = conn
            .query_row(
                "SELECT s.auth_type, s.credential_id, s.username, s.run_on_connect, s.jump_host_id, f.name
                 FROM servers s JOIN folders f ON f.id = s.folder_id WHERE s.name = 'db1'",
                [],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?)),
            )
            .unwrap();
        assert_eq!((auth.as_str(), cred.is_some(), user), ("vault", true, None));
        assert_eq!(run, "sudo -i");
        assert_eq!(jump, Some(jid));
        assert_eq!(folder, "West");
        let parent: String = conn
            .query_row("SELECT p.name FROM folders f JOIN folders p ON p.id = f.parent_id WHERE f.name = 'West'", [], |r| r.get(0))
            .unwrap();
        assert_eq!(parent, "Prod");
    }

    #[test]
    fn importing_twice_adds_nothing() {
        let conn = vault();
        let rows = vec![
            moba("web1", &["A"], "web1.example", Some("OPS"), Some("ops@bastion.example")),
            moba("web2", &["A", "B"], "web2.example", Some("OPS"), Some("ops@bastion.example")),
        ];
        import_rows(&conn, &rows).unwrap();
        let again = import_rows(&conn, &rows).unwrap();
        assert_eq!((again.added, again.already_there, again.folders_created), (0, 2, 0));
        assert!(again.logins_created.is_empty() && again.jump_hosts_created.is_empty());
        let servers: i64 = conn.query_row("SELECT COUNT(*) FROM servers", [], |r| r.get(0)).unwrap();
        assert_eq!(servers, 3);
    }

    #[test]
    fn duplicates_are_found_and_rows_go_to_the_bottom_of_their_folder() {
        let conn = vault();
        conn.execute_batch(
            "INSERT INTO folders (id, name) VALUES (7, 'A');
             INSERT INTO servers (name, host, port, folder_id, position) VALUES ('old', 'old.example', 22, 7, 4);
             INSERT INTO servers (name, host, port, folder_id, position) VALUES ('top', 'top.example', 22, NULL, 9);",
        )
        .unwrap();
        let rows = vec![
            moba("old", &["A"], "old.example", None, None),
            moba("new1", &["A"], "new1.example", None, None),
            // The same row twice in one file comes in once.
            moba("new1", &["A"], "new1.example", None, None),
            moba("new2", &["A"], "new2.example", None, None),
            moba("root", &[], "root.example", None, None),
            moba("other", &["B"], "other.example", None, None),
            // Same name and host, but another folder or port: not the same.
            moba("old", &[], "old.example", None, None),
            ImportRow { host: ImportedHost { port: 2222, ..moba("old", &["A"], "old.example", None, None).host }, key_id: None, jump_key_id: None },
        ];
        let r = import_rows(&conn, &rows).unwrap();
        assert_eq!((r.added, r.already_there), (6, 2));
        let pos = |name: &str, port: i64, top: bool| -> i64 {
            conn.query_row(
                "SELECT position FROM servers WHERE name = ?1 AND port = ?2 AND (folder_id IS NULL) = ?3",
                params![name, port, top],
                |r| r.get(0),
            )
            .unwrap()
        };
        assert_eq!((pos("new1", 22, false), pos("new2", 22, false), pos("old", 2222, false)), (5, 6, 7));
        assert_eq!((pos("root", 22, true), pos("old", 22, true)), (10, 11));
        assert_eq!(pos("other", 22, false), 0, "a new folder starts at 0");
        let again = import_rows(&conn, &rows).unwrap();
        assert_eq!((again.added, again.already_there), (0, 8));
    }

    #[test]
    fn a_telnet_session_becomes_a_telnet_server() {
        let conn = vault();
        let row = ImportRow {
            host: ImportedHost { host_alias: "switch".into(), hostname: "10.0.0.9".into(), port: 23, telnet: true, ..Default::default() },
            key_id: None,
            jump_key_id: None,
        };
        let r = import_rows(&conn, &[row, moba("web1", &[], "web1.example", None, None)]).unwrap();
        assert_eq!(r.added, 2);
        let kinds: Vec<(String, Option<String>)> = conn
            .prepare("SELECT name, protocol FROM servers ORDER BY id")
            .unwrap()
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
            .unwrap()
            .map(Result::unwrap)
            .collect();
        assert_eq!(kinds, vec![("switch".into(), Some("telnet".into())), ("web1".into(), None)]);
    }

    #[test]
    fn a_filezilla_site_keeps_its_kind_and_password() {
        let conn = vault();
        let site = |name: &str, protocol: &str, port: u16, password: Option<&str>| ImportRow {
            host: ImportedHost {
                host_alias: name.into(),
                hostname: format!("{name}.example"),
                port,
                user: "me".into(),
                protocol: Some(protocol.into()),
                password: password.map(String::from),
                ..Default::default()
            },
            key_id: None,
            jump_key_id: None,
        };
        let r = import_rows(&conn, &[site("plain", "ftp", 21, Some("s3cr3t")), site("tls", "ftps-implicit", 0, None)]).unwrap();
        assert_eq!(r.added, 2);
        let rows: Vec<(String, i64, Option<String>, Option<String>, String)> = conn
            .prepare("SELECT name, port, protocol, password, auth_type FROM servers ORDER BY id")
            .unwrap()
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)))
            .unwrap()
            .map(Result::unwrap)
            .collect();
        assert_eq!(rows, vec![
            ("plain".into(), 21, Some("ftp".into()), Some("s3cr3t".into()), "custom_pass".into()),
            ("tls".into(), 990, Some("ftps-implicit".into()), None, "custom_pass".into()),
        ]);
        // A kind the app doesn't know fails the import, not a guess at SSH.
        assert!(import_rows(&vault(), &[site("odd", "gopher", 70, None)]).is_err());
    }

    #[test]
    fn an_already_saved_jump_host_is_reused() {
        let conn = vault();
        conn.execute(
            "INSERT INTO servers (name, host, port, username, auth_type) VALUES ('my bastion', 'Bastion.example', 22, 'ops', 'custom_key')",
            [],
        )
        .unwrap();
        let r = import_rows(&conn, &[moba("web1", &[], "web1.example", None, Some("ops@bastion.example"))]).unwrap();
        assert!(r.jump_hosts_created.is_empty());
        let jump: String = conn
            .query_row("SELECT j.name FROM servers s JOIN servers j ON j.id = s.jump_host_id WHERE s.name = 'web1'", [], |r| r.get(0))
            .unwrap();
        assert_eq!(jump, "my bastion");
    }

    #[test]
    fn a_jump_named_by_alias_links_to_that_host() {
        let conn = vault();
        let mut bastion = moba("bastion", &[], "10.0.0.1", None, None);
        bastion.host.run_on_connect = None;
        let rows = vec![moba("app", &[], "10.0.0.2", None, Some("bastion")), bastion];
        let r = import_rows(&conn, &rows).unwrap();
        assert_eq!((r.added, r.jump_linked), (2, 1));
        assert!(r.jump_hosts_created.is_empty());
        let jump: String = conn
            .query_row("SELECT j.host FROM servers s JOIN servers j ON j.id = s.jump_host_id WHERE s.name = 'app'", [], |r| r.get(0))
            .unwrap();
        assert_eq!(jump, "10.0.0.1");
    }

    #[test]
    fn a_chain_of_jumps_is_reported_not_guessed() {
        let conn = vault();
        let r = import_rows(&conn, &[moba("deep", &[], "deep.example", None, Some("a@one.example,two.example:2222"))]).unwrap();
        assert_eq!(r.multi_hop, vec!["deep"]);
        assert_eq!(r.jump_linked, 0);
        let jump: Option<i64> = conn.query_row("SELECT jump_host_id FROM servers WHERE name = 'deep'", [], |r| r.get(0)).unwrap();
        assert_eq!(jump, None);
    }

    #[test]
    fn an_own_key_wins_over_a_login() {
        let conn = vault();
        let mut row = moba("git", &[], "git.example", Some("git-login"), None);
        row.host.user = "git".into();
        row.key_id = Some(2);
        let r = import_rows(&conn, &[row]).unwrap();
        assert!(r.logins_created.is_empty(), "no Login that nothing uses");
        let (auth, user, key, cred): (String, Option<String>, Option<i64>, Option<i64>) = conn
            .query_row("SELECT auth_type, username, key_id, credential_id FROM servers WHERE name = 'git'", [], |r| {
                Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))
            })
            .unwrap();
        assert_eq!((auth.as_str(), user.as_deref(), key, cred), ("custom_key", Some("git"), Some(2), None));
    }

    #[test]
    fn a_bad_rdp_host_is_reported_and_the_rest_imports() {
        let conn = vault();
        let rdp = |name: &str, host: &str| ImportRow {
            host: ImportedHost { host_alias: name.into(), hostname: host.into(), port: 3389, rdp: true, ..Default::default() },
            key_id: None,
            jump_key_id: None,
        };
        let r = import_rows(&conn, &[rdp("good", "pc1.example"), rdp("bad", "my pc"), moba("web1", &[], "web1.example", None, None)]).unwrap();
        assert_eq!((r.rdp_added, r.added), (1, 1));
        assert_eq!(r.rdp_skipped.len(), 1);
        assert!(r.rdp_skipped[0].starts_with("bad: "), "{:?}", r.rdp_skipped);
    }

    #[test]
    fn proxy_jump_none_means_no_jump_host() {
        let conn = vault();
        let r = import_rows(&conn, &[moba("web1", &[], "web1.example", None, Some("none"))]).unwrap();
        assert_eq!((r.jump_linked, r.jump_hosts_created.len()), (0, 0));
    }

    #[test]
    fn a_jump_hosts_saved_login_signs_it_in() {
        let conn = vault();
        let mut row = moba("web1", &[], "web1.example", None, Some("bastion.example"));
        row.jump_key_id = None;
        row.host.jump_credential = Some("JUMP".into());
        let r = import_rows(&conn, &[row]).unwrap();
        assert_eq!(r.logins_created, vec!["JUMP"]);
        let (auth, cred): (String, Option<i64>) = conn
            .query_row("SELECT auth_type, credential_id FROM servers WHERE name = 'bastion (jump host)'", [], |r| Ok((r.get(0)?, r.get(1)?)))
            .unwrap();
        assert_eq!((auth.as_str(), cred.is_some()), ("vault", true));
    }

    #[test]
    fn hops_parse() {
        assert_eq!(parse_hop("ops@host:2222"), Some(("ops".into(), "host".into(), 2222)));
        assert_eq!(parse_hop("host"), Some(("".into(), "host".into(), 22)));
        assert_eq!(parse_hop("u@[fe80::1]:22"), Some(("u".into(), "fe80::1".into(), 22)));
        assert_eq!(parse_hop("fe80::1"), Some(("".into(), "fe80::1".into(), 22)));
        assert_eq!(parse_hop("ssh://ops@bastion:2222"), Some(("ops".into(), "bastion".into(), 2222)));
        assert_eq!(parse_hop("host:notaport"), None);
        assert_eq!(parse_hop(""), None);
    }
}
