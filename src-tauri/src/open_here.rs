//! "Open in Submarine" from a file manager (Windows Explorer, #72):
//!
//! - Parses an optional folder path passed on the command line (fixing the
//!   trailing `"` Windows passes for drive roots like `"C:\"`).
//! - Hands that folder off to an already-running Submarine window over a
//!   per-user local endpoint (a SID-locked named pipe on Windows, a 0o700
//!   directory Unix socket elsewhere), bringing that window to the front.
//! - Otherwise starts listening and holds the folder in `PendingFolders` until
//!   the frontend unlocks and claims it via `take_open_folders`.
//!
//! Security: a folder path from Explorer only sets a local shell's starting
//! working directory (`local_term.rs`); nothing inside the folder is ever
//! read or run.

use std::path::Path;
use std::sync::Mutex;

#[derive(Default)]
pub(crate) struct PendingFolders(Mutex<Vec<String>>);

impl PendingFolders {
    pub(crate) fn push(&self, dir: String) {
        if let Ok(mut list) = self.0.lock() {
            if list.len() < 32 {
                list.push(dir);
            }
        }
    }

    pub(crate) fn take(&self) -> Vec<String> {
        self.0.lock().map(|mut g| std::mem::take(&mut *g)).unwrap_or_default()
    }
}

/// Clean one CLI argument into a plain folder string without control chars.
/// Strips a stray trailing `"` produced when Windows passes `"C:\"` as `C:\"`.
pub(crate) fn clean_folder_arg(raw: &str) -> Option<String> {
    let mut s = raw.trim();
    if s.is_empty() || s.starts_with('-') {
        return None;
    }
    if s.starts_with('"') && s.ends_with('"') && s.len() >= 2 {
        s = &s[1..s.len() - 1];
    } else if s.ends_with('"') {
        s = &s[..s.len() - 1];
    }
    if s.is_empty() || s.len() > 4096 || s.chars().any(char::is_control) {
        return None;
    }
    Some(without_verbatim(s))
}

fn without_verbatim(path: &str) -> String {
    if let Some(unc) = path.strip_prefix(r"\\?\UNC\") {
        return format!(r"\\{unc}");
    }
    if let Some(rest) = path.strip_prefix(r"\\?\") {
        let b = rest.as_bytes();
        if b.len() >= 3 && b[0].is_ascii_alphabetic() && b[1] == b':' && b[2] == b'\\' {
            return rest.to_string();
        }
    }
    path.to_string()
}

/// Validate that `cleaned` refers to an existing directory on disk.
pub(crate) fn verified_dir(raw: &str) -> Option<String> {
    let cleaned = clean_folder_arg(raw)?;
    std::fs::metadata(Path::new(&cleaned))
        .ok()
        .filter(|m| m.is_dir())
        .map(|_| cleaned)
}

/// First existing directory in CLI arguments (skipping argv[0] and `--...` flags).
pub(crate) fn folder_from_args<I, S>(args: I) -> Option<String>
where
    I: IntoIterator<Item = S>,
    S: AsRef<std::ffi::OsStr>,
{
    for arg in args.into_iter().skip(1) {
        let Some(s) = arg.as_ref().to_str() else { continue };
        if s == "--mcp" || s.starts_with("--") {
            return None;
        }
        if let Some(dir) = verified_dir(s) {
            return Some(dir);
        }
    }
    None
}

#[cfg(desktop)]
mod desktop {
    use super::*;
    use tauri::{Emitter as _, Manager as _};

    #[cfg(windows)]
    const ENDPOINT_FILE: &str = "open-here.pipe";
    #[cfg(not(windows))]
    const SOCKET_FILE: &str = "open-here.sock";
    #[cfg(windows)]
    const PIPE_PREFIX: &str = r"\\.\pipe\submarine-open-";

    fn deliver(app: &tauri::AppHandle, raw: &str) -> bool {
        let Some(dir) = verified_dir(raw) else {
            return false;
        };
        if let Some(w) = app.get_webview_window("main") {
            let _ = w.unminimize();
            let _ = w.show();
            let _ = w.set_focus();
        }
        app.state::<PendingFolders>().push(dir.clone());
        let _ = app.emit("submarine-open-folder", &dir);
        true
    }

    #[cfg(not(windows))]
    pub(crate) fn send_to_unix_socket(sock: &Path, dir: &str) -> bool {
        use std::io::{BufRead, BufReader, Write};
        use std::os::unix::net::UnixStream;
        let Ok(mut stream) = UnixStream::connect(sock) else {
            return false;
        };
        let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(2)));
        let _ = stream.set_write_timeout(Some(std::time::Duration::from_secs(2)));
        if stream.write_all(format!("{dir}\n").as_bytes()).is_err() || stream.flush().is_err() {
            return false;
        }
        let mut line = String::new();
        BufReader::new(stream).read_line(&mut line).is_ok() && line.trim() == "OK"
    }

    #[cfg(not(windows))]
    pub(crate) fn listen_unix_socket(
        sock: &Path,
        on_dir: impl Fn(String) -> bool + Send + Sync + 'static,
    ) -> std::io::Result<()> {
        use std::io::{BufRead, BufReader, Read, Write};
        use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
        use std::os::unix::net::UnixListener;
        if let Some(parent) = sock.parent() {
            let mut b = std::fs::DirBuilder::new();
            b.recursive(true).mode(0o700);
            let _ = b.create(parent);
        }
        let _ = std::fs::remove_file(sock);
        let listener = UnixListener::bind(sock)?;
        let _ = std::fs::set_permissions(sock, std::fs::Permissions::from_mode(0o600));
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let mut line = String::new();
                let ok = BufReader::new(&stream).take(8192).read_line(&mut line).is_ok()
                    && on_dir(line.trim_end_matches(['\r', '\n']).to_string());
                let mut w = stream;
                let _ = w.write_all(if ok { b"OK\n" } else { b"ERR\n" });
            }
        });
        Ok(())
    }

    #[cfg(windows)]
    fn try_handoff_pipe(data_dir: &Path, dir: &str) -> bool {
        use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
        let path = data_dir.join(ENDPOINT_FILE);
        let Ok(name) = std::fs::read_to_string(&path) else {
            return false;
        };
        let name = name.trim().to_string();
        if !name.starts_with(PIPE_PREFIX) {
            return false;
        }
        let Ok(rt) = tokio::runtime::Builder::new_current_thread().enable_all().build() else {
            return false;
        };
        rt.block_on(async move {
            let client = tokio::time::timeout(
                std::time::Duration::from_secs(2),
                async {
                    loop {
                        match tokio::net::windows::named_pipe::ClientOptions::new().open(&name) {
                            Ok(c) => return Ok(c),
                            Err(e) if e.raw_os_error() == Some(231) => {
                                tokio::time::sleep(std::time::Duration::from_millis(25)).await;
                            }
                            Err(e) => return Err(e),
                        }
                    }
                },
            )
            .await;
            let Ok(Ok(mut c)) = client else {
                return false;
            };
            if c.write_all(format!("{dir}\n").as_bytes()).await.is_err() || c.flush().await.is_err() {
                return false;
            }
            let mut reply = String::new();
            let read = tokio::time::timeout(
                std::time::Duration::from_secs(2),
                BufReader::new(c).read_line(&mut reply),
            )
            .await;
            matches!(read, Ok(Ok(_)) if reply.trim() == "OK")
        })
    }

    /// Open terminal here's pipe, for a second launch to hand its folder to
    /// this window. Only its name is made here; the pipe itself is made in
    /// the task that serves it (serve_pipe).
    #[cfg(windows)]
    fn start_pipe_listener(app: tauri::AppHandle, data_dir: &Path) {
        use rand::Rng as _;
        let mut bytes = [0u8; 8];
        rand::rng().fill_bytes(&mut bytes);
        let hex: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
        let name = format!("{PIPE_PREFIX}{hex}");
        tauri::async_runtime::spawn(serve_pipe(name, data_dir.join(ENDPOINT_FILE), move |raw| deliver(&app, &raw)));
    }

    /// Serves the pipe `name`: each line a second launch sends goes to
    /// `on_dir`, answered OK or ERR. The name goes in `endpoint` once the
    /// pipe is up. The pipe is made here, in the runtime: a Tokio pipe joins
    /// the runtime's reactor, and made in `setup`, on the main thread, it
    /// panicked, so the app closed as it opened (#325).
    #[cfg(windows)]
    async fn serve_pipe(name: String, endpoint: std::path::PathBuf, on_dir: impl Fn(String) -> bool + Send + Sync + 'static) {
        use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
        let Ok(sd) = crate::ai_tabs::channel::pipe::OnlyMe::new() else {
            return;
        };
        let Ok(mut server) = crate::ai_tabs::channel::pipe::instance(&name, &sd, true) else {
            return;
        };
        if let Some(parent) = endpoint.parent() {
            let _ = tokio::fs::create_dir_all(parent).await;
        }
        let _ = tokio::fs::write(&endpoint, &name).await;
        let on_dir = std::sync::Arc::new(on_dir);
        loop {
            if server.connect().await.is_err() {
                match crate::ai_tabs::channel::pipe::instance(&name, &sd, false) {
                    Ok(s) => server = s,
                    Err(_) => tokio::time::sleep(std::time::Duration::from_millis(100)).await,
                }
                continue;
            }
            let next = loop {
                match crate::ai_tabs::channel::pipe::instance(&name, &sd, false) {
                    Ok(s) => break s,
                    Err(_) => tokio::time::sleep(std::time::Duration::from_millis(100)).await,
                }
            };
            let conn = std::mem::replace(&mut server, next);
            let on_dir = std::sync::Arc::clone(&on_dir);
            tauri::async_runtime::spawn(async move {
                let (r, mut w) = tokio::io::split(conn);
                let mut line = String::new();
                let ok = BufReader::new(r).take(8192).read_line(&mut line).await.is_ok()
                    && on_dir(line.trim_end_matches(['\r', '\n']).to_string());
                let _ = w.write_all(if ok { b"OK\n" } else { b"ERR\n" }).await;
                let _ = w.flush().await;
            });
        }
    }

    /// The pipe starts as `setup` starts it, from a plain thread outside the
    /// runtime, and a second launch hands it a folder (#325: made outside
    /// the runtime, the pipe closed the app at start).
    #[cfg(all(test, windows))]
    mod pipe_tests {
        use super::*;
        use std::time::{Duration, Instant};

        #[test]
        fn a_second_launch_hands_its_folder_over_to_a_pipe_started_outside_the_runtime() {
            let dir = std::env::temp_dir().join(format!("submarine-open-here-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            let (tx, rx) = std::sync::mpsc::channel::<String>();
            let name = format!("{PIPE_PREFIX}test{}", std::process::id());
            tauri::async_runtime::spawn(serve_pipe(name, dir.join(ENDPOINT_FILE), move |raw| tx.send(raw).is_ok()));
            let start = Instant::now();
            while !std::fs::read_to_string(dir.join(ENDPOINT_FILE)).is_ok_and(|n| n.starts_with(PIPE_PREFIX)) {
                assert!(start.elapsed() < Duration::from_secs(10), "the pipe never came up");
                std::thread::sleep(Duration::from_millis(20));
            }
            assert!(try_handoff_pipe(&dir, r"C:\Users\me\work"));
            assert_eq!(rx.recv_timeout(Duration::from_secs(5)).unwrap(), r"C:\Users\me\work");
            let _ = std::fs::remove_dir_all(&dir);
        }
    }

    /// Hand off a CLI folder argument to an already-running Submarine window
    /// if one is listening, returning `false` so this second launch exits
    /// before creating its own window; otherwise record the folder and listen.
    pub(crate) fn setup(app: &tauri::AppHandle) -> bool {
        let cli_dir = folder_from_args(std::env::args_os());
        let data_dir = app.path().app_local_data_dir().ok();

        if let (Some(dir), Some(dd)) = (&cli_dir, &data_dir) {
            #[cfg(windows)]
            if try_handoff_pipe(dd, dir) {
                return false;
            }
            #[cfg(not(windows))]
            if send_to_unix_socket(&dd.join(SOCKET_FILE), dir) {
                return false;
            }
        }

        if let Some(dir) = cli_dir {
            app.state::<PendingFolders>().push(dir);
        }

        if let Some(dd) = data_dir {
            #[cfg(windows)]
            start_pipe_listener(app.clone(), &dd);
            #[cfg(not(windows))]
            {
                let handle = app.clone();
                let _ = listen_unix_socket(&dd.join(SOCKET_FILE), move |raw| deliver(&handle, &raw));
            }
        }
        true
    }
}

#[cfg(desktop)]
pub(crate) fn setup(app: &tauri::AppHandle) -> bool {
    desktop::setup(app)
}

#[cfg(not(desktop))]
pub(crate) fn setup(_app: &tauri::AppHandle) -> bool {
    true
}

#[tauri::command]
pub(crate) fn take_open_folders(state: tauri::State<'_, PendingFolders>) -> Vec<String> {
    state.take()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cli_folder_arg_cleaning_and_validation() {
        let dir = std::env::temp_dir();
        let dir_str = dir.to_string_lossy().into_owned();
        assert_eq!(folder_from_args(["submarine", &dir_str]), Some(dir_str.clone()));
        assert_eq!(folder_from_args(["submarine", "--mcp", &dir_str]), None);
        assert_eq!(folder_from_args(["submarine", "--unknown", &dir_str]), None);
        assert_eq!(folder_from_args(["submarine", "/nonexistent-submarine-dir-99999"]), None);

        // Windows Explorer drive root quirk: `"C:\"` passes `C:\"` as arg.
        assert_eq!(clean_folder_arg(r#"C:\""#).as_deref(), Some(r"C:\"));
        assert_eq!(clean_folder_arg(r#"\\?\C:\Users\bob"#).as_deref(), Some(r"C:\Users\bob"));
        assert_eq!(clean_folder_arg("--mcp"), None);
        assert_eq!(clean_folder_arg("foo\0bar"), None);
        assert_eq!(clean_folder_arg("foo\nbar"), None);
    }

    #[test]
    fn pending_folders_drains_once_and_caps_queue() {
        let q = PendingFolders::default();
        for i in 0..40 {
            q.push(format!("/tmp/d-{i}"));
        }
        let taken = q.take();
        assert_eq!(taken.len(), 32);
        assert!(q.take().is_empty());
    }

    #[cfg(all(unix, desktop))]
    #[test]
    fn unix_socket_hands_off_folder_to_running_instance() {
        let dir = std::env::temp_dir().join(format!("sub-open-here-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let sock = dir.join("open-here.sock");
        let received = std::sync::Arc::new(Mutex::new(Vec::<String>::new()));
        let rec = std::sync::Arc::clone(&received);
        desktop::listen_unix_socket(&sock, move |p| {
            if let Some(d) = verified_dir(&p) {
                rec.lock().unwrap().push(d);
                true
            } else {
                false
            }
        })
        .unwrap();

        let target = dir.to_string_lossy().into_owned();
        assert!(desktop::send_to_unix_socket(&sock, &target));
        assert!(!desktop::send_to_unix_socket(&sock, "/nonexistent-dir-123456"));
        assert_eq!(received.lock().unwrap().as_slice(), &[target]);
        let _ = std::fs::remove_dir_all(&dir);
    }
}

#[cfg(test)]
mod hook_tests {
    use crate::fork_hooks::assert_hooks;

    #[test]
    fn the_hooks_are_in_place() {
        assert_hooks(
            "lib.rs",
            include_str!("lib.rs"),
            &[
                ("", "mod open_here;", 1),
                ("run", "PendingFolders", 1),
                ("run", "open_here::setup(", 1),
                ("", "open_here::take_open_folders,", 1),
            ],
        );
        // The pipe is made in the task that serves it, never in `setup`'s
        // own call: outside the runtime it closed the app at start (#325).
        assert_hooks(
            "open_here.rs",
            include_str!("open_here.rs"),
            &[
                ("start_pipe_listener", "pipe::instance(", 0),
                ("start_pipe_listener", "OnlyMe::new(", 0),
                ("start_pipe_listener", "tauri::async_runtime::spawn(serve_pipe(", 1),
                ("serve_pipe", "pipe::instance(", 3),
            ],
        );
    }
}
