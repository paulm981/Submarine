//! A server whose jump host was deleted (#51) is never connected directly
//! without asking.
//!
//! The synced link (`servers.jump_host_id`) is still cleared when a jump host
//! goes, on the device that deletes it (tree_moves::unlink_jump_hosts) and on
//! every other one as the deletion arrives (lib.rs, apply_tombstone): a link to
//! a row that's gone would follow the server into merges and exports. What
//! keeps it from quietly going direct is a note on this device, in a table of
//! its own that never syncs: the servers that lost their jump host, with its
//! name. While a server has one, a terminal, SFTP, a Wall, Monitoring and Ping
//! all refuse it before any network connection, with a message saying why,
//! and the tab offers **Connect directly** and **Pick a jump host**.
//!
//! The note counts only while the server has no jump host: one picked since
//! (by its form, or by a sync that brought one) is used as normal. Saving the
//! server's form clears it, and so does **Connect directly**.
//!
//! A jump host deleted on another device is the original project's to note
//! now (lib.rs, `LOST_LINKS` and `refuse_lost_jump_host`, their #496): this
//! device's own note is for one deleted here. `reason` reads both, so the tab
//! offers the same two choices either way.

use rusqlite::{params, Connection, OptionalExtension};

/// The start of the error a refused connection returns: the page shows the
/// two choices for it.
pub(crate) const CODE: &str = "[JUMP_GONE]";

const SCHEMA: &str = "CREATE TABLE IF NOT EXISTS jump_hosts_gone (server_id INTEGER PRIMARY KEY, jump_name TEXT NOT NULL DEFAULT '')";

fn db(code: &'static str) -> impl Fn(rusqlite::Error) -> String {
    move |e| format!("[DATABASE] {}: {}", code, e)
}

/// Made when first needed, so every vault (and every test's) has it.
fn ensure(conn: &Connection) -> Result<(), String> {
    conn.execute(SCHEMA, []).map(|_| ()).map_err(db("JUMP_GONE_TABLE_FAILED"))
}

/// Before jump host `jump_id` is deleted here: each server that goes through
/// it is noted, with its name. (A deletion from another device is noted by
/// the original project's sync: `reason`.)
pub(crate) fn note_behind(conn: &Connection, jump_id: i64) -> Result<(), String> {
    // Its logins that tabs share take no more tabs (jump_pool.rs).
    crate::jump_pool::forget_saved(jump_id);
    ensure(conn)?;
    conn.execute(
        "INSERT OR REPLACE INTO jump_hosts_gone(server_id, jump_name)
         SELECT s.id, COALESCE((SELECT name FROM servers WHERE id = ?1), '')
         FROM servers s WHERE s.jump_host_id = ?1 AND s.id <> ?1",
        params![jump_id],
    )
    .map(|_| ())
    .map_err(db("JUMP_GONE_NOTE_FAILED"))
}

/// Each server's jump host before a sync merge: the server, the jump host
/// and its name. See `forget_gone`.
pub(crate) fn links_before(conn: &Connection) -> Vec<(i64, i64, String)> {
    let Ok(mut stmt) = conn.prepare(
        "SELECT s.id, s.jump_host_id, COALESCE(j.name, '') FROM servers s JOIN servers j ON j.id = s.jump_host_id WHERE s.id <> j.id",
    ) else {
        return Vec::new();
    };
    stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
        .map(|rows| rows.flatten().collect())
        .unwrap_or_default()
}

/// After a sync merge: the jump hosts it deleted, of those in `before`
/// (`links_before`): their logins that tabs share take no more tabs
/// (jump_pool.rs). The servers behind them are refused by the original
/// project's note of the lost link (lib.rs, `LOST_LINKS`; their #496), which
/// `reason` reads too.
pub(crate) fn forget_gone(conn: &Connection, before: &[(i64, i64, String)]) {
    for (_, jump, _) in before {
        if !conn.query_row("SELECT EXISTS(SELECT 1 FROM servers WHERE id = ?1)", params![jump], |r| r.get::<_, bool>(0)).unwrap_or(true) {
            crate::jump_pool::forget_saved(*jump);
        }
    }
}

/// The note goes: the server's form was saved, or the user chose to connect
/// directly.
pub(crate) fn clear(conn: &Connection, server_id: i64) -> Result<(), String> {
    ensure(conn)?;
    conn.execute("DELETE FROM jump_hosts_gone WHERE server_id = ?1", params![server_id])
        .map(|_| ())
        .map_err(db("JUMP_GONE_CLEAR_FAILED"))
}

/// What's said when such a server would connect.
pub(crate) fn message(server: &str, jump: &str) -> String {
    let server = if server.trim().is_empty() { "This server" } else { server.trim() };
    let jump = jump.trim();
    let whose = if jump.is_empty() { format!("{server}'s jump host") } else { format!("{server}'s jump host ({jump})") };
    format!("{whose} was deleted, so Submarine won't connect it directly without asking.")
}

/// Why `server_id` mustn't connect now, if it mustn't: its jump host was
/// deleted (the note), or its link points at a server that isn't there (a
/// vault from before the note). `None` when it has a jump host, or never lost
/// one.
pub(crate) fn reason(conn: &Connection, server_id: i64) -> Option<String> {
    let (name, jump_id, jump_exists): (Option<String>, Option<i64>, bool) = conn
        .query_row(
            "SELECT s.name, s.jump_host_id, EXISTS(SELECT 1 FROM servers j WHERE j.id = s.jump_host_id) FROM servers s WHERE s.id = ?1",
            params![server_id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .optional()
        .ok()
        .flatten()?;
    let name = name.unwrap_or_default();
    if jump_id.is_some() && jump_exists {
        return None;
    }
    let noted: Option<String> = conn
        .query_row("SELECT jump_name FROM jump_hosts_gone WHERE server_id = ?1", params![server_id], |r| r.get(0))
        .optional()
        .ok()
        .flatten();
    match (jump_id, noted) {
        (_, Some(jump)) => Some(message(&name, &jump)),
        (Some(_), None) => Some(message(&name, "")),
        // Deleted on another device: the original project's note (their
        // #496), in their words.
        (None, None) => crate::refuse_lost_jump_host(conn, server_id).err(),
    }
}

/// `Err` (starting with CODE) when `server_id` mustn't connect now. A link
/// that still points at a server that isn't there is left to each way there,
/// which fails on it in the original project's words ("jump host not found";
/// the monitor's "isn't there any more", their #494): it never goes direct.
pub(crate) fn refuse(conn: &Connection, server_id: i64) -> Result<(), String> {
    let linked = conn
        .query_row("SELECT jump_host_id IS NOT NULL FROM servers WHERE id = ?1", params![server_id], |r| r.get::<_, bool>(0))
        .unwrap_or(false);
    match reason(conn, server_id) {
        Some(why) if !linked => Err(format!("{CODE} {why}")),
        _ => Ok(()),
    }
}

/// **Connect directly**, from a refused connection's choices: the note goes,
/// and a link left pointing at nothing is cleared, as an edit of the server
/// that syncs like any other. The host key is checked as usual when it
/// connects.
#[tauri::command]
pub async fn jump_host_connect_directly(state: tauri::State<'_, crate::DbState>, server_id: i32) -> Result<(), String> {
    {
        let guard = state.conn.lock().map_err(|_| "[STATE] LOCK_FAILED")?;
        let conn = guard.as_ref().ok_or("[STATE] DATABASE_NOT_INITIALIZED")?;
        connect_directly(conn, i64::from(server_id))?;
    }
    crate::save_vault_internal(&state)
}

fn connect_directly(conn: &Connection, server_id: i64) -> Result<(), String> {
    clear(conn, server_id)?;
    // The original project's note of the same (lib.rs, `LOST_LINKS`; their
    // #496) goes too, or it would refuse the server in turn.
    conn.execute_batch(crate::LOST_LINKS).map_err(db("JUMP_GONE_DIRECT_FAILED"))?;
    conn.execute(
        "DELETE FROM lost_links WHERE tab = 'servers' AND col = 'jump_host_id' AND uuid = (SELECT uuid FROM servers WHERE id = ?1)",
        params![server_id],
    )
    .map_err(db("JUMP_GONE_DIRECT_FAILED"))?;
    conn.execute(
        "UPDATE servers SET jump_host_id = NULL
         WHERE id = ?1 AND jump_host_id IS NOT NULL AND NOT EXISTS(SELECT 1 FROM servers j WHERE j.id = servers.jump_host_id)",
        params![server_id],
    )
    .map(|_| ())
    .map_err(db("JUMP_GONE_DIRECT_FAILED"))
}

/// "Resume all"'s answer (lib.rs, monitor_resume_all) once it has started
/// what it could: the servers it `skipped` (id, name), which couldn't be
/// reached as set up, stay paused and are named.
pub(crate) fn resume_skipped(db_state: &crate::DbState, skipped: Vec<(i32, String)>) -> Result<(), String> {
    if skipped.is_empty() {
        return Ok(());
    }
    {
        let guard = db_state.conn.lock().map_err(|_| "lock")?;
        let conn = guard.as_ref().ok_or("db not ready")?;
        for (node_id, _) in &skipped {
            conn.execute("UPDATE monitor_configs SET paused = 1 WHERE node_id = ?1", [node_id])
                .map_err(|e| e.to_string())?;
        }
    }
    crate::save_vault_internal(db_state)?;
    let names: Vec<&str> = skipped.iter().map(|(_, name)| name.as_str()).collect();
    Err(format!(
        "Couldn't start monitoring {}: check how {} reached (the app log says why).",
        names.join(", "),
        if names.len() == 1 { "it's" } else { "they're" }
    ))
}

/// The app log's line for a server "Resume all" couldn't start, which it
/// skips to go on with the rest: "db-01's jump host (web-gw) was deleted, so
/// Submarine won't connect it directly without asking. Skipped."
pub(crate) fn resume_skipped_line(name: &str, why: &str) -> String {
    match why.strip_prefix(CODE) {
        Some(said) => format!("{} Skipped.", said.trim()),
        None => format!("{name}: {why}. Skipped."),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The app's own tables (fork_hooks::app_table), so a column a sync
    /// renames fails here.
    fn vault() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        // `folders` first: `servers` names it in a foreign key.
        for table in ["folders", "servers"] {
            conn.execute_batch(&crate::fork_hooks::app_table(table)).unwrap();
        }
        conn.execute_batch(
            "INSERT INTO servers (id, name, jump_host_id, uuid) VALUES (1, 'web-gw', NULL, 'u1'), (2, 'db-01', 1, 'u2'), (3, 'web-01', 1, 'u3'), (4, 'tool', NULL, 'u4');",
        )
        .unwrap();
        conn
    }

    #[test]
    fn a_server_whose_jump_host_was_deleted_is_refused_until_asked() {
        let conn = vault();
        note_behind(&conn, 1).unwrap();
        // What deleting it does to the synced link.
        conn.execute_batch("UPDATE servers SET jump_host_id = NULL WHERE jump_host_id = 1; DELETE FROM servers WHERE id = 1;").unwrap();
        let err = refuse(&conn, 2).unwrap_err();
        assert_eq!(err, "[JUMP_GONE] db-01's jump host (web-gw) was deleted, so Submarine won't connect it directly without asking.");
        assert!(refuse(&conn, 3).is_err());
        assert!(refuse(&conn, 4).is_ok(), "never had one");
        // Connect directly: asked, so it may.
        connect_directly(&conn, 2).unwrap();
        assert!(refuse(&conn, 2).is_ok());
        // A jump host picked since counts, whatever the note says.
        conn.execute("UPDATE servers SET jump_host_id = 4 WHERE id = 3", []).unwrap();
        assert!(refuse(&conn, 3).is_ok());
    }

    // A link to a server that isn't there: each way there fails on it in the
    // original project's words, so `refuse` leaves it to them; Ping says why.
    #[test]
    fn a_link_to_a_server_that_isnt_there_is_named_and_left_to_each_way() {
        let conn = vault();
        conn.execute("UPDATE servers SET jump_host_id = 99 WHERE id = 4", []).unwrap();
        assert!(refuse(&conn, 4).is_ok());
        assert_eq!(reason(&conn, 4).as_deref(), Some("tool's jump host was deleted, so Submarine won't connect it directly without asking."));
        connect_directly(&conn, 4).unwrap();
        let jump: Option<i64> = conn.query_row("SELECT jump_host_id FROM servers WHERE id = 4", [], |r| r.get(0)).unwrap();
        assert_eq!(jump, None, "the dangling link is cleared");
        assert!(refuse(&conn, 4).is_ok());
    }

    #[test]
    fn one_whose_jump_host_was_deleted_on_another_device_is_refused_too() {
        let conn = vault();
        // What the original project's sync leaves (lib.rs, LOST_LINKS).
        conn.execute_batch(crate::LOST_LINKS).unwrap();
        conn.execute_batch(
            "UPDATE servers SET jump_host_id = NULL WHERE id = 3;
             INSERT INTO lost_links(tab, uuid, col, ref_uuid) VALUES ('servers', 'u3', 'jump_host_id', 'gone');",
        )
        .unwrap();
        let err = refuse(&conn, 3).unwrap_err();
        assert!(err.starts_with("[JUMP_GONE] The jump host web-01 went through was deleted on another device."), "{err}");
        // Connect directly: asked, so it may, and the original project's
        // check agrees.
        connect_directly(&conn, 3).unwrap();
        assert!(refuse(&conn, 3).is_ok());
        assert!(crate::refuse_lost_jump_host(&conn, 3).is_ok());
    }

    // Every hook into this file from the original project's code is where it
    // belongs (fork_hooks.rs): a merge that drops one fails here, while the
    // rule's own tests above would still pass.
    #[test]
    fn the_hooks_are_in_place() {
        use crate::fork_hooks::assert_hooks;
        let mut lib = vec![
            ("set_server_jump_host", "jump_gone::clear(", 1),
            ("monitor_resume_all", "jump_gone::resume_skipped_line(&name, &e)", 1),
            ("monitor_resume_all", "jump_gone::resume_skipped(&db_state, skipped)", 1),
            ("run", "jump_gone::jump_host_connect_directly", 1),
        ];
        // Every way of connecting to a saved server asks first: the original
        // project's check of the way there (their #496) asks this too.
        lib.push(("check_way_to", "jump_gone::refuse(", 1));
        for opens in ["initiate_connection", "initiate_rdp", "rdp_builtin_open", "telnet_connect", "vnc_open", "ftp_connect", "resolve_node_auth_for_monitor"] {
            lib.push((opens, "check_way_to(conn, ", 1));
        }
        assert_hooks("lib.rs", include_str!("lib.rs"), &lib);
        assert_hooks("tree_moves.rs", include_str!("tree_moves.rs"), &[("unlink_jump_hosts", "jump_gone::note_behind(", 1)]);
        // The sync merge's batch, out of lib.rs into a fork file (#163).
        assert_hooks(
            "sync_merge.rs",
            include_str!("sync_merge.rs"),
            &[("merge_batch", "jump_gone::links_before(", 1), ("merge_batch", "jump_gone::forget_gone(", 1)],
        );
        assert_hooks("ping.rs", include_str!("ping.rs"), &[("read_server", "jump_gone::reason(", 1)]);
    }
}
