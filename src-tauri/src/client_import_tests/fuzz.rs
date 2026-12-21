//! Deterministic adversarial & property-based fuzz tests for the import parsers (#61):
//! MobaXterm (.ini), PuTTY (.reg), OpenSSH (~/.ssh/config), and FileZilla (.xml).
//! Runs under normal `cargo test` with zero GitHub Actions cron cost.
//!
//! Each case checks what its importer promises about any input, not only
//! that it doesn't panic (#316): what it refuses and in what words, that no
//! more hosts come out than the text could hold, that the names the picker
//! keys its rows by stay unique, and the limits each keeps (FileZilla's host
//! names, users and passwords; ports that are never 0).

use super::*;
use crate::session_import::ImportedHost;
use crate::{parse_filezilla_sites, parse_mobaxterm_sessions, parse_putty_reg};
use std::collections::HashSet;

/// Fast deterministic PRNG (SplitMix64) so failures are 100% reproducible.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn pick<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        &items[(self.next() as usize) % items.len()]
    }

    fn usize_below(&mut self, n: usize) -> usize {
        (self.next() as usize) % n
    }
}

const FRAGMENTS: &[&str] = &[
    "", " ", "\t", "\r\n", "\n", "\0", "\u{feff}",
    "%", "%%", "%20", "%ZZ", "%E2%82", "%h", "%r", "%u", "%%h",
    "__PTVIRG__", "__PIPE__", "__DBLQUO__", "__DIEZE__", "__PERCENT__",
    "Host ", "HostName ", "User ", "Port ", "ProxyJump ", "IdentityFile ", "Match host ",
    "!*", "*", "?", "=", "\"", "'", "\\", "[", "]", "<", ">", "&amp;", "&quot;",
    "0", "22", "65535", "65536", "-1", "999999999999", "dword:ffffffff", "dword:zzzz",
    "[Bookmarks]\r\n", "SubRep=", "ImgNum=42\r\n",
    "[HKEY_CURRENT_USER\\Software\\SimonTatham\\PuTTY\\Sessions\\",
    "\"HostName\"=", "\"PortNumber\"=", "\"Protocol\"=", "\"UserName\"=",
    "Windows Registry Editor Version 5.00\r\n",
    "# comment\n", "none", "auto", "bastion", "a,b,c",
    "109", "91", "128", "ssh", "telnet", "serial", "raw",
    "_ProfileDir_\\", "_CurrentDrive_:", "_MyDocuments_\\",
    "äöü", "€", "🔑", "../..", "\x1b[31m",
];

/// Ports a fuzzed FileZilla site gives.
const PORTS: &[&str] = &["0", "21", "65535", "65536", "-1", "x", ""];

fn synth_input(rng: &mut Rng, header: &str, max_parts: usize) -> String {
    let mut s = String::from(header);
    let count = 1 + rng.usize_below(max_parts);
    for _ in 0..count {
        s.push_str(rng.pick(FRAGMENTS));
    }
    s
}

type Row = (String, String, u16, String, Vec<String>);

/// What a parse gave, in a form to compare two parses by.
fn rows(got: &Result<Vec<ImportedHost>, String>) -> Result<Vec<Row>, String> {
    got.as_ref()
        .map(|hosts| hosts.iter().map(|h| (h.host_alias.clone(), h.hostname.clone(), h.port, h.user.clone(), h.folder.clone().unwrap_or_default())).collect())
        .map_err(Clone::clone)
}

/// What every MobaXterm parse promises, whatever `text` is.
fn check_mobaxterm(text: &str, got: &Result<Vec<ImportedHost>, String>) {
    let hosts = match got {
        Err(e) => return assert_eq!(e, "No MobaXterm SSH or RDP sessions found in the pasted text.", "{text:?}"),
        Ok(hosts) => hosts,
    };
    assert!(!hosts.is_empty(), "Ok with no sessions: {text:?}");
    assert!(hosts.len() <= text.lines().count(), "more sessions than lines: {text:?}");
    let mut seen = HashSet::new();
    for h in hosts {
        // A session's own fields: split at `#` and `%`, trimmed.
        assert!(!h.hostname.is_empty() && h.hostname.trim() == h.hostname && !h.hostname.contains(['%', '#']), "host {:?} in {text:?}", h.hostname);
        assert_ne!(h.port, 0, "{text:?}");
        assert!(h.folder.iter().flatten().all(|f| !f.is_empty() && f.trim() == f && !f.contains('\\')), "folder {:?} in {text:?}", h.folder);
        assert!(seen.insert((h.folder.clone(), h.host_alias.clone())), "two sessions named {:?} in {:?}: {text:?}", h.host_alias, h.folder);
        if let Some(login) = &h.credential {
            assert!(!login.trim().is_empty() && h.user.is_empty(), "{text:?}");
        }
        if h.proxy_jump.is_none() {
            assert!(h.jump_identity_file.is_none() && h.jump_credential.is_none(), "a jump host's key or login with no jump host: {text:?}");
        }
        if h.rdp {
            assert!(h.identity_file.is_none() && h.proxy_jump.is_none() && h.run_on_connect.is_none(), "an RDP link keeps only host, port and user: {text:?}");
        }
        assert!(!h.telnet && h.protocol.is_none() && h.password.is_none(), "{text:?}");
    }
}

/// All of MobaXterm's entry points on `text`: they agree, and keep their
/// promises; the "not imported" line, when there is one, is the dialog's
/// sentence.
fn check_all_mobaxterm(text: &str) {
    let got = parse_mobaxterm_sessions_in(text, Some(r"C:\Users\ä"), Some(r"C:\Users\ä\Docs"));
    check_mobaxterm(text, &got);
    let plain = parse_mobaxterm_sessions(text);
    check_mobaxterm(text, &plain);
    assert_eq!(rows(&plain), rows(&got), "the folders a path names don't change which sessions there are: {text:?}");
    if let Some(line) = mobaxterm_skipped(text) {
        assert!(line.starts_with("Not imported: ") && line.ends_with("Submarine imports SSH and RDP sessions."), "{line:?}");
    }
}

/// What every PuTTY parse promises, whatever `text` is.
fn check_putty(text: &str, got: &Result<Vec<ImportedHost>, String>) {
    let hosts = match got {
        Err(e) => return assert!(e.starts_with("No PuTTY"), "{e:?} for {text:?}"),
        Ok(hosts) => hosts,
    };
    assert!(!hosts.is_empty(), "Ok with no sessions: {text:?}");
    let headers = text.lines().filter(|l| l.trim().starts_with('[')).count();
    assert!(hosts.len() <= headers, "more sessions than session keys: {text:?}");
    for (i, h) in hosts.iter().enumerate() {
        assert_eq!(h.row, i.to_string(), "the picker's keys: {text:?}");
        assert!(!h.host_alias.is_empty(), "{text:?}");
        assert!(!h.hostname.is_empty() && h.hostname.trim() == h.hostname, "host {:?} in {text:?}", h.hostname);
        assert_ne!(h.port, 0, "{text:?}");
        assert!(h.identity_file.is_none() && h.proxy_jump.is_none() && h.protocol.is_none() && h.password.is_none() && !h.rdp, "{text:?}");
    }
}

/// The paste box's parse of a PuTTY export is parse_putty_reg's, and its
/// "not imported" line the dialog's sentence.
fn check_pasted_putty(text: &str) {
    let trimmed = text.trim();
    let pasted = parse_client_hosts(text.to_string());
    let putty_path = !trimmed.lines().any(|l| l.trim_start().starts_with("[Bookmarks"))
        && !trimmed.starts_with('[')
        && !trimmed.starts_with('<')
        && crate::session_import::is_putty_reg(trimmed);
    if putty_path {
        assert_eq!(rows(&pasted), rows(&parse_putty_reg(trimmed)), "{text:?}");
    }
    match parse_client_import(text.to_string()) {
        Ok(found) => {
            assert_eq!(rows(&Ok(found.hosts)), rows(&pasted), "{text:?}");
            if let Some(line) = found.skipped {
                assert!(line.starts_with("Not imported: "), "{line:?}");
            }
        }
        Err(e) => assert_eq!(Err(e), rows(&pasted).map(|_| ()), "{text:?}"),
    }
}

/// What every OpenSSH config parse promises, whatever `text` is.
fn check_ssh_config(text: &str, hosts: &[ImportedHost]) {
    // Each alias is a word of a `Host` line, a quoted one perhaps (`"a"=b`
    // is two).
    let words = text.split(|c: char| c.is_whitespace() || c == '"').filter(|w| !w.is_empty()).count();
    assert!(hosts.len() <= words, "more hosts than words: {text:?}");
    let mut seen = HashSet::new();
    for (i, h) in hosts.iter().enumerate() {
        assert_eq!(h.row, i.to_string(), "the picker's keys: {text:?}");
        let alias = &h.host_alias;
        assert!(!alias.is_empty() && !alias.contains(['*', '?']) && !alias.starts_with('!'), "a pattern taken for a host: {alias:?} in {text:?}");
        assert!(seen.insert(alias.to_lowercase()), "{alias:?} twice in {text:?}");
        assert!(!h.hostname.trim().is_empty() || h.hostname == *alias, "host {:?} in {text:?}", h.hostname);
        assert!(h.proxy_jump.as_deref().is_none_or(|j| !j.eq_ignore_ascii_case("none")), "{text:?}");
        assert!(h.protocol.is_none() && h.password.is_none() && !h.rdp && !h.telnet, "{text:?}");
    }
}

/// resolve_proxy_jump_aliases only spells out jumps: the hosts and all else
/// stay as they were.
fn check_resolve(text: &str, hosts: &mut [ImportedHost]) {
    let before = rows(&Ok(hosts.to_vec()));
    let jumps: Vec<bool> = hosts.iter().map(|h| h.proxy_jump.is_some()).collect();
    crate::resolve_proxy_jump_aliases(hosts);
    assert_eq!(rows(&Ok(hosts.to_vec())), before, "{text:?}");
    assert_eq!(hosts.iter().map(|h| h.proxy_jump.is_some()).collect::<Vec<_>>(), jumps, "{text:?}");
}

/// What every FileZilla parse promises, whatever `text` is.
fn check_filezilla(text: &str, got: &Result<Vec<ImportedHost>, String>) {
    let hosts = match got {
        Err(e) => {
            let known = e == "The site list has no FTP or SFTP sites to import."
                || e == "The site list is too big to read"
                || e.starts_with("This isn't a FileZilla site list");
            return assert!(known, "{e:?}");
        }
        Ok(hosts) => hosts,
    };
    assert!(!hosts.is_empty() && hosts.len() <= text.matches("Server").count(), "{text:?}");
    let mut names = HashSet::new();
    for h in hosts {
        assert!(!h.host_alias.is_empty() && names.insert(h.host_alias.clone()), "name {:?} in {text:?}", h.host_alias);
        let host = &h.hostname;
        assert!(!host.is_empty() && host.len() <= 253 && !host.chars().any(|c| c.is_whitespace() || c.is_control()), "host {host:?} in {text:?}");
        assert!(!h.user.contains(['\r', '\n', '\0']), "user {:?} in {text:?}", h.user);
        assert!(h.password.as_deref().is_none_or(|p| !p.is_empty() && !p.contains(['\r', '\n', '\0'])), "a password with a line break or NUL: {text:?}");
        assert_ne!(h.port, 0, "{text:?}");
        assert!(matches!(h.protocol.as_deref(), None | Some("ftps" | "ftps-implicit" | "ftp")), "{:?}", h.protocol);
        assert!(h.identity_file.is_none() || h.protocol.is_none(), "a key file for an FTP site: {text:?}");
        assert!(h.proxy_jump.is_none() && h.credential.is_none() && !h.rdp && !h.telnet, "{text:?}");
    }
}

#[test]
fn mobaxterm_parser_keeps_its_promises_on_fuzzed_or_adversarial_ini() {
    let mut rng = Rng(0x61_4d_6f_62_61_u64);
    let fixed = [
        "",
        "\0\0\r\n\u{feff}",
        "[Bookmarks]\nSubRep=ä\\ö\\€\nImgNum=42\nbad=not%enough",
        "[Bookmarks]\r\nSubRep=\r\nImgNum=41\r\nweird=0%h%%%-1%-1%__PERCENT____PTVIRG____PIPE__%%%",
        &export(&[session("unicode-ä€🔑", 109, "0%ä.example%99999%[ops]%%-1%-1%echo € && __PIPE__%jump%badport%%%_ProfileDir_\\k")]),
        &export(&[session("bad-port-neg", 109, "0%host%-5%u%%-1%-1%%%%%0%0%0%%%-1")]),
        &export(&[session("many-percents", 109, &"%".repeat(500))]),
        &export(&[session("rdp-short", 91, "4%rdp.example")]),
        // An RDP session's other fields mean something else: no jump host.
        &export(&[session("rdp-jump", 91, "4%rdp.example%3389%u%%-1%-1%cmd%jump.example%22%ju%-1%0%0%%k%jk")]),
    ];
    for case in fixed {
        check_all_mobaxterm(case);
    }
    // Port 0 is the usual port; one name many times in a folder comes out
    // once each.
    let zero = export(&[session("z", 109, "0%host%0%u"), session("r", 91, "4%rdp.example%0")]);
    check_all_mobaxterm(&zero);
    let ports: Vec<u16> = parse_mobaxterm_sessions_in(&zero, None, None).unwrap().iter().map(|h| h.port).collect();
    assert_eq!(ports, [22, 3389]);
    let same = export(&vec![session("same", 109, "0%h.example%22%u"); 3]);
    check_all_mobaxterm(&same);
    let names: Vec<String> = parse_mobaxterm_sessions_in(&same, None, None).unwrap().into_iter().map(|h| h.host_alias).collect();
    assert_eq!(names, ["same", "same (2)", "same (3)"]);
    for _ in 0..400 {
        let fuzzed = synth_input(&mut rng, "[Bookmarks]\r\nImgNum=42\r\n", 40);
        check_all_mobaxterm(&fuzzed);

        let line = synth_input(&mut rng, "fuzz=", 28);
        let wrapped = export(&[line]);
        check_all_mobaxterm(&wrapped);
    }
}

#[test]
fn putty_reg_parser_keeps_its_promises_on_fuzzed_or_adversarial_reg() {
    let mut rng = Rng(0x61_50_75_54_54_79_u64);
    let fixed = [
        "",
        "\u{feff}Windows Registry Editor Version 5.00\r\n",
        "REGEDIT4\r\n[HKEY_CURRENT_USER\\Software\\SimonTatham\\PuTTY\\Sessions\\%ZZ%E2%82%ä]\r\n\"HostName\"=\"h\"\r\n\"PortNumber\"=dword:ffffffff\r\n",
        "[HKEY_CURRENT_USER\\Software\\SimonTatham\\PuTTY\\Sessions\\unclosed\"quote\r\n\"HostName\"=\"bad\\\"\\\\\"\r\n\"Protocol\"=\"ssh\"\r\n\"PortNumber\"=dword:not_hex\r\n",
        "[HKEY_CURRENT_USER\\Software\\SimonTatham\\PuTTY\\Sessions\\]\r\n\"HostName\"=\"\"\r\n",
        "Windows Registry Editor Version 5.00\r\n[HKEY_CURRENT_USER\\Software\\SimonTatham\\PuTTY\\Sessions\\blank]\r\n\"HostName\"=\"   \"\r\n\"PortNumber\"=dword:00000000\r\n",
        "Windows Registry Editor Version 5.00\r\n[HKEY_CURRENT_USER\\Software\\SimonTatham\\PuTTY\\Sessions\\zero]\r\n\"HostName\"=\"h\"\r\n\"PortNumber\"=dword:00000000\r\n\"Protocol\"=\"telnet\"\r\n",
    ];
    for case in fixed {
        check_putty(case, &parse_putty_reg(case));
        check_pasted_putty(case);
    }
    // A session with no host isn't one to connect to; port 0 is the usual port.
    assert_eq!(parse_putty_reg(fixed[5]).err().as_deref(), Some("No PuTTY sessions found in the pasted text."));
    let zero = parse_putty_reg(fixed[6]).unwrap();
    assert_eq!((zero[0].port, zero[0].telnet), (23, true));
    for _ in 0..400 {
        let fuzzed = synth_input(
            &mut rng,
            "Windows Registry Editor Version 5.00\r\n[HKEY_CURRENT_USER\\Software\\SimonTatham\\PuTTY\\Sessions\\f%20z]\r\n",
            36,
        );
        check_putty(&fuzzed, &parse_putty_reg(&fuzzed));
        check_pasted_putty(&fuzzed);
    }
}

#[test]
fn ssh_config_parser_and_jump_resolver_keep_their_promises_on_fuzzed_inputs() {
    let mut rng = Rng(0x61_53_53_48_63_u64);
    let fixed = [
        "",
        "\u{feff}\0\r\n",
        "Host a\n\tHostName %h.%h.example\n\tIdentityFile ~/.ssh/%%h-%r-%u-%p\n\tProxyJump a,b,self\n",
        "Host !* *\n\tHostName = \"unterminated\n\tPort 99999999999999999999\n\tPort not_a_num\n",
        "Match all host *\n\tHostName bad\nHost good\n\tHostName äöü.example\n\tUser €\n",
        "Host ",
        &"Host h\n\tProxyJump h\n".repeat(20),
        "Host web? db* !bad real\n\tProxyJump none\nHost REAL\n",
    ];
    for case in fixed {
        let mut hosts = crate::parse_ssh_config_text(case);
        check_ssh_config(case, &hosts);
        check_resolve(case, &mut hosts);
    }
    // Patterns are never hosts; an alias again in another case is the same
    // host; `ProxyJump none` is no jump.
    let hosts = crate::parse_ssh_config_text(fixed[7]);
    assert_eq!(hosts.iter().map(|h| h.host_alias.as_str()).collect::<Vec<_>>(), ["real"]);
    assert_eq!(hosts[0].proxy_jump, None);
    assert!(crate::parse_ssh_config_text(fixed[3]).is_empty());
    for _ in 0..400 {
        let fuzzed = synth_input(&mut rng, "", 48);
        let mut hosts = crate::parse_ssh_config_text(&fuzzed);
        check_ssh_config(&fuzzed, &hosts);
        check_resolve(&fuzzed, &mut hosts);
    }
}

/// A FileZilla site list of `sites` (each a `<Server>`'s inside).
fn filezilla(sites: &[&str]) -> String {
    let servers: String = sites.iter().map(|s| format!("<Server>{s}</Server>")).collect();
    format!("<FileZilla3><Servers>{servers}</Servers></FileZilla3>")
}

/// `s` as XML text: markup escaped, and the control characters XML 1.0
/// can't hold at all (NUL, ESC...) as `\u{fffd}`, so the list parses.
fn xml_text(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            '<' => "&lt;".to_string(),
            '>' => "&gt;".to_string(),
            '&' => "&amp;".to_string(),
            c if u32::from(c) < 0x20 && !matches!(c, '\t' | '\n' | '\r') => "\u{fffd}".to_string(),
            c => c.to_string(),
        })
        .collect()
}

#[test]
fn filezilla_xml_parser_keeps_its_promises_on_fuzzed_or_malformed_xml() {
    let mut rng = Rng(0x61_46_5a_78_6d_u64);
    let long_host = format!("<Host>{}</Host><Protocol>1</Protocol>", "h".repeat(254));
    let fixed = [
        String::new(),
        "<FileZilla3><Servers><Server><Host>h</Host><Port>abc</Port><Pass encoding=\"base64\">!!!not-b64!!!</Pass></Server></Servers></FileZilla3>".into(),
        "<FileZilla3><Servers><Folder>ä<Server><Host>h</Host><Protocol>1</Protocol><Name><![CDATA[x<y>]]></Name></Server>".into(),
        "<FileZilla3><Servers><Server><Host>&amp;&#99999999;</Host></Server></Servers></FileZilla3>".into(),
        "<NotFileZilla><Servers><Server><Host>h</Host></Server></Servers></NotFileZilla>".into(),
        // Hostile sites, each left out: a host too long for DNS, or with a
        // space, a tab or a control character in it; a user with a line
        // break.
        filezilla(&[&long_host]),
        filezilla(&["<Host>a b</Host>", "<Host>a&#9;b</Host>", "<Host>a&#x85;b</Host>", "<Host>a&#x9b;b</Host>"]),
        filezilla(&["<Host>u.example</Host><User>me&#10;rm -rf /</User><Logontype>1</Logontype>", "<Host>v.example</Host><User>a&#13;b</User>"]),
        // Kept, but not a password with a line break or a NUL in it.
        filezilla(&[
            "<Host>p.example</Host><Pass encoding=\"base64\">YQpi</Pass><Logontype>1</Logontype><Name>nl</Name>",
            "<Host>p.example</Host><Pass encoding=\"base64\">YQBi</Pass><Logontype>1</Logontype><Name>nul</Name>",
            "<Host>p.example</Host><Pass>a&#13;b</Pass><Logontype>1</Logontype><Name>cr</Name>",
            "<Host>p.example</Host><Port>0</Port><Pass encoding=\"base64\">czNjcjN0</Pass><Logontype>1</Logontype><Name>ok</Name>",
        ]),
        // One name many times: each comes out once.
        filezilla(&["<Host>a.example</Host><Name>same</Name>"; 3]),
    ];
    for case in &fixed {
        check_filezilla(case, &parse_filezilla_sites(case));
    }
    for hostile in &fixed[5..=7] {
        assert_eq!(parse_filezilla_sites(hostile).err().as_deref(), Some("The site list has no FTP or SFTP sites to import."), "{hostile}");
    }
    let at_limit = filezilla(&[&format!("<Host>{}</Host><Protocol>1</Protocol>", "h".repeat(253))]);
    assert_eq!(parse_filezilla_sites(&at_limit).unwrap()[0].hostname.len(), 253);
    let kept = parse_filezilla_sites(&fixed[8]).unwrap();
    let passwords: Vec<(&str, Option<&str>, u16)> = kept.iter().map(|h| (h.host_alias.as_str(), h.password.as_deref(), h.port)).collect();
    assert_eq!(passwords, [("nl", None, 21), ("nul", None, 21), ("cr", None, 21), ("ok", Some("s3cr3t"), 21)]);
    let same = parse_filezilla_sites(&fixed[9]).unwrap();
    assert_eq!(same.iter().map(|h| h.host_alias.as_str()).collect::<Vec<_>>(), ["same", "same (2)", "same (3)"]);
    for _ in 0..250 {
        let fuzzed = synth_input(&mut rng, "<FileZilla3><Servers>", 36);
        check_filezilla(&fuzzed, &parse_filezilla_sites(&fuzzed));
    }
    // Fuzzed sites in a list that parses, so the checks on each site run.
    for _ in 0..250 {
        let host = synth_input(&mut rng, "", 6);
        let user = synth_input(&mut rng, "", 6);
        let site = format!("<Host>{}</Host><User>{}</User><Port>{}</Port>", xml_text(&host), xml_text(&user), rng.pick(PORTS));
        let list = filezilla(&[&site, "<Host>ok.example</Host>"]);
        check_filezilla(&list, &parse_filezilla_sites(&list));
    }
}
