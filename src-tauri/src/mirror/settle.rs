//! Which files a mirror pushes, with their mode, once a burst of saves has
//! settled; and how many patterns a mirror may carry.
//!
//! The fork's own, moved here out of mirror.rs (#136) so a sync with the
//! original project doesn't conflict on it. mirror.rs brings it back in with
//! `use settle::*`.

use super::*;

/// Whether attributes are a regular file's. russh-sftp's `is_regular` only
/// asks whether the regular-file bit is among the type bits, which a link's
/// type (0o120000) and a socket's (0o140000) also have.
pub(crate) fn is_plain_file(attrs: &FileAttributes) -> bool {
    attrs.permissions.is_some_and(|p| p & 0o170000 == 0o100000)
}

/// A symbolic link, by the file type in its permissions (lstat).
pub(crate) fn is_link(attrs: &FileAttributes) -> bool {
    attrs.permissions.is_some_and(|p| p & 0o170000 == 0o120000)
}

/// The permissions of a file pushed in place of a link: the local file's,
/// no more open than the file the link led to; with none of its own (a
/// Windows disk), the target's; with neither, 0600.
pub(crate) fn link_replaced_mode(local: Option<u32>, led_to: Option<u32>) -> u32 {
    match (local, led_to.filter(|&m| m != 0)) {
        (Some(l), Some(t)) => l & t,
        (Some(l), None) => l,
        (None, Some(t)) => t,
        (None, None) => 0o600,
    }
}

/// The permissions a pushed file takes over from the one it replaces:
/// without setuid and setgid, which would run it as whoever owned the old
/// file.
pub(crate) fn pushed_mode(old: u32) -> u32 {
    old & 0o1777
}

/// What a pushed file is given before it's closed, through its open handle
/// (FSETSTAT), not by path: by the time the upload ends, a link to another
/// file can be in the temporary file's place, and a change by path would
/// land on that file. Only where the handle won't take them, and the file
/// isn't already as it should be, `settle_after_close` sets them by path.
#[derive(Clone, Copy, Default)]
pub(crate) struct Settle {
    /// The replaced file's owner and group; best effort.
    pub(crate) owner: Option<(u32, u32)>,
    /// The exact permissions. Creating the file went through the server's
    /// umask, so it's no more open than this already.
    pub(crate) mode: Option<u32>,
    /// Whether failing to set `mode` fails the upload.
    pub(crate) mode_required: bool,
}

/// The permissions of a pushed file whose open handle wouldn't take them,
/// once it's closed: an FTP server that allows one connection can't change
/// them while the upload holds it (#367). They're set by path then, as the
/// original project does, and only on the file itself, never through a link
/// put in its place. When the server can't set them either, a copy more open
/// than `settle.mode` isn't put in place: a private file stays private.
/// `on_handle`: how setting them through the open handle went.
pub(crate) async fn settle_after_close(sftp: &SftpSession, tmp: &str, settle: Settle, on_handle: Result<(), String>) -> Result<(), String> {
    let (Some(mode), Err(why)) = (settle.mode, on_handle) else { return Ok(()) };
    let there = sftp.symlink_metadata(tmp).await.ok();
    if there.as_ref().is_some_and(|a| !is_plain_file(a)) {
        return Err("something else took the upload's place before it was finished".into());
    }
    // An FTP server that doesn't list permissions says 0: not known.
    let now = there.as_ref().and_then(|a| a.permissions).map(|p| p & 0o7777).filter(|&p| p != 0);
    let more_open = now.is_some_and(|p| p & 0o777 & !mode != 0);
    // Created with them (SFTP passes them with the create): nothing is
    // changed by path where it needn't be.
    if now == Some(mode & 0o7777) {
        return Ok(());
    }
    if there.is_some() {
        let attrs = FileAttributes { permissions: Some(mode), ..FileAttributes::empty() };
        if sftp.set_metadata(tmp, attrs).await.is_ok() {
            return Ok(());
        }
    }
    if settle.mode_required || more_open {
        return Err(format!("couldn't give it the permissions {mode:o}: {why}"));
    }
    Ok(())
}

/// At most this many patterns in each of a mirror's lists ("Only these",
/// "Skip these"), and at most this many characters in each. A saved mirror
/// is part of its server's record and syncs with a shared profile, so its
/// lists come from whoever else writes to that profile: every pattern is
/// a regex checked against every path a scan meets (#288).
pub(crate) static MAX_PATTERNS: usize = 100;
pub(crate) static MAX_PATTERN_CHARS: usize = 512;

/// Refuses a mirror whose pattern lists are over the bounds, with a message
/// that says which list and what to do. Called where a mirror starts or is
/// previewed, before a pattern is compiled.
pub(crate) fn patterns_in_bounds(spec: &MirrorSpec) -> Result<(), String> {
    for (list, name) in [(&spec.includes, "Only these"), (&spec.excludes, "Skip these")] {
        if list.len() > MAX_PATTERNS {
            return Err(format!(
                "\"{name}\" has {} patterns. A mirror takes at most {MAX_PATTERNS} in each list: remove some, or put them together with * and ?.",
                list.len()
            ));
        }
        if list.iter().any(|p| p.chars().count() > MAX_PATTERN_CHARS) {
            return Err(format!("A pattern in \"{name}\" is longer than {MAX_PATTERN_CHARS} characters. Make it shorter."));
        }
    }
    Ok(())
}

// Every call from the original project's code into this file (fork_hooks.rs):
// a sync that drops one, or the lines that bring the file in, fails here.
#[cfg(test)]
mod hook_tests {
    use crate::fork_hooks::assert_hooks;

    #[test]
    fn the_hooks_are_in_place() {
        assert_hooks(
            "mirror.rs",
            include_str!("../mirror.rs"),
            &[
                ("", "mod settle;", 1),
                ("", "pub(crate) use settle::*;", 1),
                ("start", "patterns_in_bounds(&spec)?;", 1),
                ("dry_run", "patterns_in_bounds(&spec)?;", 1),
                // A push looks at what's there without following a link, and
                // writes a new file it made itself (#317).
                ("sftp_upload_file", "sftp.symlink_metadata(remote).await.ok()", 1),
                ("sftp_upload_file", "there.clone().filter(is_plain_file)", 1),
                ("sftp_upload_file", "link_replaced_mode(local, led_to)", 1),
                ("sftp_upload_file", "map(pushed_mode)", 1),
                ("shell_sync_put", "map(pushed_mode)", 1),
                ("shell_sync_scan", "!is_plain_file(a)", 1),
                ("sftp_stream_file", "OpenFlags::EXCLUDE", 1),
                // The permissions go on after close when the open file
                // wouldn't take them (#367).
                ("sftp_stream_file", "settle_after_close(sftp, tmp, settle, on_handle).await?;", 1),
                // A pull leaves out a login folder and marks what it brings.
                ("sftp_download_file", "login_folders.may_hold_server_file(local)", 1),
                ("sftp_download_file", "crate::local_open::mark_from_internet(local)", 1),
                ("run_mirror", "Arc::new(crate::LoginFolders::new())", 1),
            ],
        );
    }
}

#[cfg(test)]
mod pattern_bound_tests {
    use super::*;

    fn spec(includes: Vec<String>, excludes: Vec<String>) -> MirrorSpec {
        MirrorSpec {
            local: String::new(),
            remote: "/srv".into(),
            soft_delete: true,
            excludes,
            includes,
            direction: "both".into(),
            conflict_resolution: "local".into(),
        }
    }

    fn many(n: usize) -> Vec<String> {
        (0..n).map(|i| format!("*.ext{i}")).collect()
    }

    #[test]
    fn lists_at_the_bound_are_taken() {
        let long = "a".repeat(MAX_PATTERN_CHARS);
        let mut full = many(MAX_PATTERNS - 1);
        full.push(long.clone());
        assert_eq!(patterns_in_bounds(&spec(full.clone(), full)), Ok(()));
        // Characters, not bytes: 512 two-byte letters are within it.
        assert_eq!(patterns_in_bounds(&spec(vec!["é".repeat(MAX_PATTERN_CHARS)], vec![])), Ok(()));
        assert_eq!(patterns_in_bounds(&spec(vec![], vec![])), Ok(()));
    }

    #[test]
    fn one_pattern_too_many_is_refused() {
        let only = patterns_in_bounds(&spec(many(MAX_PATTERNS + 1), vec![])).unwrap_err();
        assert!(only.contains("\"Only these\" has 101 patterns"), "{only}");
        let skip = patterns_in_bounds(&spec(vec![], many(MAX_PATTERNS + 1))).unwrap_err();
        assert!(skip.contains("\"Skip these\" has 101 patterns"), "{skip}");
    }

    #[test]
    fn one_character_too_long_is_refused() {
        let long = vec!["a".repeat(MAX_PATTERN_CHARS + 1)];
        let only = patterns_in_bounds(&spec(long.clone(), vec![])).unwrap_err();
        assert!(only.contains("\"Only these\" is longer than 512"), "{only}");
        let skip = patterns_in_bounds(&spec(vec![], long)).unwrap_err();
        assert!(skip.contains("\"Skip these\" is longer than 512"), "{skip}");
    }
}

#[cfg(test)]
mod link_mode_tests {
    use super::link_replaced_mode;

    /// A link's replacement is no more open than what it led to, never
    /// setuid, and private when nothing says otherwise.
    #[test]
    fn a_link_replaced_is_no_more_open_than_its_target() {
        assert_eq!(link_replaced_mode(Some(0o644), Some(0o600)), 0o600, "a private target stays private");
        assert_eq!(link_replaced_mode(Some(0o640), Some(0o755)), 0o640, "the local file's when it's tighter");
        assert_eq!(link_replaced_mode(None, Some(0o600)), 0o600, "Windows: the target's");
        assert_eq!(link_replaced_mode(Some(0o755), None), 0o755, "a dangling link: the local file's");
        assert_eq!(link_replaced_mode(None, None), 0o600);
        assert_eq!(link_replaced_mode(None, Some(0)), 0o600, "none told is none known");
    }
}

#[cfg(test)]
mod ftp_mode_tests {
    use super::*;
    use russh_sftp::protocol::{Attrs, Handle, Name, Status, StatusCode};
    use std::collections::BTreeMap;
    use std::sync::{Arc, Mutex as StdMutex};

    /// A server as the FTP adapter is on one that allows one connection
    /// (ftp_sftp.rs): a new file gets the server's own permissions, and a
    /// change through the open file can't be made while the upload holds
    /// the connection. `chmod`: whether it takes SITE CHMOD at all.
    struct OneConnection {
        files: Arc<StdMutex<BTreeMap<String, (u32, Vec<u8>)>>>,
        chmod: bool,
        by_path: Arc<std::sync::atomic::AtomicUsize>,
    }

    fn ok(id: u32) -> Status {
        Status { id, status_code: StatusCode::Ok, error_message: "Ok".into(), language_tag: "en-US".into() }
    }

    impl russh_sftp::server::Handler for OneConnection {
        type Error = StatusCode;

        fn unimplemented(&self) -> StatusCode {
            StatusCode::OpUnsupported
        }
        async fn stat(&mut self, id: u32, path: String) -> Result<Attrs, StatusCode> {
            self.lstat(id, path).await
        }
        async fn lstat(&mut self, id: u32, path: String) -> Result<Attrs, StatusCode> {
            if path == "/srv" {
                return Ok(Attrs { id, attrs: FileAttributes { permissions: Some(0o040755), ..Default::default() } });
            }
            let files = self.files.lock().unwrap();
            let (mode, data) = files.get(&path).ok_or(StatusCode::NoSuchFile)?;
            Ok(Attrs { id, attrs: FileAttributes { permissions: Some(0o100000 | mode), size: Some(data.len() as u64), ..Default::default() } })
        }
        async fn realpath(&mut self, id: u32, path: String) -> Result<Name, StatusCode> {
            Ok(Name { id, files: vec![russh_sftp::protocol::File::dummy(path)] })
        }
        async fn open(&mut self, id: u32, filename: String, _flags: OpenFlags, _attrs: FileAttributes) -> Result<Handle, StatusCode> {
            self.files.lock().unwrap().insert(filename.clone(), (0o644, Vec::new()));
            Ok(Handle { id, handle: filename })
        }
        async fn write(&mut self, id: u32, handle: String, _offset: u64, data: Vec<u8>) -> Result<Status, StatusCode> {
            self.files.lock().unwrap().get_mut(&handle).ok_or(StatusCode::Failure)?.1.extend(data);
            Ok(ok(id))
        }
        async fn close(&mut self, id: u32, _handle: String) -> Result<Status, StatusCode> {
            Ok(ok(id))
        }
        async fn fsetstat(&mut self, _id: u32, _handle: String, _attrs: FileAttributes) -> Result<Status, StatusCode> {
            Err(StatusCode::Failure)
        }
        async fn setstat(&mut self, id: u32, path: String, attrs: FileAttributes) -> Result<Status, StatusCode> {
            if attrs.permissions.is_some() {
                self.by_path.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            }
            if !self.chmod {
                return Err(StatusCode::OpUnsupported);
            }
            let mut files = self.files.lock().unwrap();
            let file = files.get_mut(&path).ok_or(StatusCode::NoSuchFile)?;
            file.0 = attrs.permissions.map_or(file.0, |p| p & 0o7777);
            Ok(ok(id))
        }
        async fn remove(&mut self, id: u32, path: String) -> Result<Status, StatusCode> {
            self.files.lock().unwrap().remove(&path).map(|_| ok(id)).ok_or(StatusCode::NoSuchFile)
        }
        async fn rename(&mut self, id: u32, old: String, new: String) -> Result<Status, StatusCode> {
            let mut files = self.files.lock().unwrap();
            if files.contains_key(&new) {
                return Err(StatusCode::Failure);
            }
            let file = files.remove(&old).ok_or(StatusCode::NoSuchFile)?;
            files.insert(new, file);
            Ok(ok(id))
        }
    }

    #[allow(clippy::type_complexity)]
    async fn server(chmod: bool, there: &[(&str, u32)]) -> (SftpSession, Arc<StdMutex<BTreeMap<String, (u32, Vec<u8>)>>>, Arc<std::sync::atomic::AtomicUsize>) {
        let files = Arc::new(StdMutex::new(
            there.iter().map(|(name, mode)| (format!("/srv/{name}"), (*mode, b"old".to_vec()))).collect::<BTreeMap<_, _>>(),
        ));
        let (client, server) = tokio::io::duplex(64 * 1024);
        // Permissions changed by path.
        let by_path = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        russh_sftp::server::run(server, OneConnection { files: Arc::clone(&files), chmod, by_path: Arc::clone(&by_path) }).await;
        (SftpSession::new(client).await.unwrap(), files, by_path)
    }

    fn local_file(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("submarine-ftp-mode-{}-{name}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("f");
        std::fs::write(&path, "new").unwrap();
        path
    }

    // #367: on an FTP server that allows one connection, the permissions
    // couldn't be set while the file was open, and a private file's copy
    // came out readable by everyone.
    #[tokio::test]
    async fn the_permissions_are_set_once_the_file_is_closed() {
        let local = local_file("closed");
        let (sftp, files, by_path) = server(true, &[(".env", 0o600), ("deploy.sh", 0o755), ("page.html", 0o644)]).await;
        sftp_upload_file(&sftp, &local, "/srv/.env", false).await.unwrap();
        sftp_upload_file(&sftp, &local, "/srv/deploy.sh", false).await.unwrap();
        // Already as it should be: nothing is changed by path.
        let before = by_path.load(std::sync::atomic::Ordering::Relaxed);
        sftp_upload_file(&sftp, &local, "/srv/page.html", false).await.unwrap();
        assert_eq!(by_path.load(std::sync::atomic::Ordering::Relaxed), before);
        let files = files.lock().unwrap();
        assert_eq!(files["/srv/.env"], (0o600, b"new".to_vec()));
        assert_eq!(files["/srv/deploy.sh"], (0o755, b"new".to_vec()));
        assert_eq!(files["/srv/page.html"], (0o644, b"new".to_vec()));
        assert!(!files.keys().any(|name| name.ends_with(MIRROR_TEMP)), "{:?}", files.keys());
    }

    // A server that can't change permissions at all: a copy that would be
    // more open than the file it replaces isn't put in its place; one that
    // wouldn't goes up as before.
    #[tokio::test]
    async fn a_copy_more_open_than_the_file_it_replaces_is_refused() {
        let local = local_file("refused");
        let (sftp, files, _) = server(false, &[(".env", 0o600), ("page.html", 0o644)]).await;
        let e = sftp_upload_file(&sftp, &local, "/srv/.env", false).await.unwrap_err();
        assert!(e.contains("600"), "{e}");
        sftp_upload_file(&sftp, &local, "/srv/page.html", false).await.unwrap();
        let files = files.lock().unwrap();
        assert_eq!(files["/srv/.env"], (0o600, b"old".to_vec()), "left as it was");
        assert_eq!(files["/srv/page.html"], (0o644, b"new".to_vec()));
        assert!(!files.keys().any(|name| name.ends_with(MIRROR_TEMP)), "{:?}", files.keys());
    }
}
