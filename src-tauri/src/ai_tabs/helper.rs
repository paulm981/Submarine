//! `submarine --mcp`: the helper an AI tool started from Home's menu runs as
//! its MCP server. No window and no app: it finds the running Submarine
//! through the channel's address in its environment, introduces itself with
//! its AI tab's token, and then passes MCP's lines between its stdin/stdout
//! and the app unchanged.
//!
//! main.rs runs it before anything else, so the app's own capture of
//! stdout and stderr (applog.rs) never starts and stdout stays the MCP
//! channel. On Windows the release build is a windowed program; its stdin and
//! stdout are still the pipes the AI tool hands it.
//!
//! Started any other way (by hand, or by an AI tool outside Submarine) it
//! has no token and connects to nothing, unless it's given `--connect
//! "<name>"` (#387): then it's an AI app you started yourself (Claude
//! Desktop, the Codex app, Antigravity, T3 Code). It finds the app through
//! the channel's Where file, introduces itself by that name, and the app
//! asks you before it's an AI tab. Inside an AI tool Submarine started (its
//! token is in the environment) `--connect` is ignored and the token is used:
//! your own entry, by the same name as Home's (`submarine-ssh-bridge`), may be
//! the one the tool runs there, and it's still that AI tab.

use super::channel;
use std::time::Duration;
use tokio::io::{AsyncRead, AsyncWrite, AsyncWriteExt, BufReader};

/// After the AI tool closes stdin, how long the app's last answers may take
/// to come through before the helper ends anyway. A named pipe (Windows) has
/// no half-close, so the app can't be told the input is over and the helper
/// can't wait for the app to close first.
const LAST_ANSWERS: Duration = Duration::from_secs(1);

/// The helper's whole run; the process's exit code.
pub fn main() -> i32 {
    let started_from_home = std::env::var_os(channel::ENV_TOKEN).is_some_and(|t| !t.is_empty());
    if !started_from_home {
        match connect_name(std::env::args_os().skip(2)) {
            None => {}
            Some(Err(e)) => {
                eprintln!("submarine --mcp: {e}");
                return 2;
            }
            Some(Ok(name)) => return main_outside(&name),
        }
    }
    let addr = std::env::var(channel::ENV_ADDR).unwrap_or_default();
    let token = zeroize::Zeroizing::new(std::env::var(channel::ENV_TOKEN).unwrap_or_default());
    let app_pid = std::env::var(channel::ENV_PID).ok().and_then(|p| p.trim().parse::<u32>().ok());
    if addr.is_empty() || token.is_empty() {
        eprintln!("submarine --mcp: only an AI tool started from Submarine's Home menu can connect to Submarine.");
        return 2;
    }
    let rt = match tokio::runtime::Builder::new_current_thread().enable_all().build() {
        Ok(rt) => rt,
        Err(e) => {
            eprintln!("submarine --mcp: {e}");
            return 1;
        }
    };
    let result = rt.block_on(relay(tokio::io::stdin(), tokio::io::stdout(), &addr, &token, app_pid));
    // stdin's reader thread may still be blocked on a read: don't wait for it.
    rt.shutdown_background();
    match result {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("submarine --mcp: {e}");
            1
        }
    }
}

/// The name after `--connect` (or `--connect=<name>`), checked; None when
/// it isn't given. `args`: what follows `--mcp`.
pub(crate) fn connect_name(args: impl IntoIterator<Item = std::ffi::OsString>) -> Option<Result<String, String>> {
    let mut args = args.into_iter();
    while let Some(a) = args.next() {
        let a = a.to_string_lossy().into_owned();
        let raw = if a == "--connect" {
            match args.next() {
                Some(v) => v.to_string_lossy().into_owned(),
                None => String::new(),
            }
        } else if let Some(v) = a.strip_prefix("--connect=") {
            v.to_string()
        } else {
            continue;
        };
        return Some(channel::outside_name(&raw));
    }
    None
}

/// An AI app you started yourself (#387): find the app, and connect as `name`.
fn main_outside(name: &str) -> i32 {
    let Some(path) = channel::where_path() else {
        eprintln!("submarine --mcp: AI tools aren't available on this system.");
        return 1;
    };
    let w = match channel::read_where(&path) {
        Ok(w) => w,
        Err(e) => {
            eprintln!("submarine --mcp: {e}");
            return 1;
        }
    };
    let rt = match tokio::runtime::Builder::new_current_thread().enable_all().build() {
        Ok(rt) => rt,
        Err(e) => {
            eprintln!("submarine --mcp: {e}");
            return 1;
        }
    };
    let result = rt.block_on(relay_connect(tokio::io::stdin(), tokio::io::stdout(), &w.addr, name, Some(w.pid)));
    rt.shutdown_background();
    match result {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("submarine --mcp: {e}");
            1
        }
    }
}

/// Connect to the app at `addr` as the app you started yourself `name`
/// (#387), then pass lines both ways as `relay` does.
pub(crate) async fn relay_connect<I, O>(input: I, output: O, addr: &str, name: &str, app_pid: Option<u32>) -> Result<(), String>
where
    I: AsyncRead + Unpin,
    O: AsyncWrite + Unpin,
{
    relay_as(input, output, addr, Intro::Connect(name), app_pid).await
}

/// How the helper introduces itself.
enum Intro<'a> {
    /// An AI tab's token, from Home's menu.
    Token(&'a str),
    /// An app you started yourself, by name (#387).
    Connect(&'a str),
}

/// Connect to the app at `addr` as the AI tab `token` names, then pass
/// `input` to it and what it sends to `output`, until either side ends.
/// `app_pid`: the app's process id; the token isn't sent to another.
pub(crate) async fn relay<I, O>(input: I, output: O, addr: &str, token: &str, app_pid: Option<u32>) -> Result<(), String>
where
    I: AsyncRead + Unpin,
    O: AsyncWrite + Unpin,
{
    relay_as(input, output, addr, Intro::Token(token), app_pid).await
}

async fn relay_as<I, O>(mut input: I, mut output: O, addr: &str, intro: Intro<'_>, app_pid: Option<u32>) -> Result<(), String>
where
    I: AsyncRead + Unpin,
    O: AsyncWrite + Unpin,
{
    let (stream, server_pid) = channel::connect_to(addr)
        .await
        .map_err(|e| format!("Couldn't reach Submarine ({e}). Is it running, with AI tools on in Settings?"))?;
    if !channel::may_be_the_app(server_pid, app_pid) {
        return Err(match intro {
            Intro::Token(_) => "Another program has taken the place of Submarine's AI channel, so nothing was sent to it. Close this AI tab in Submarine and start a new one.".into(),
            Intro::Connect(_) => "Another program has taken the place of Submarine's AI channel, so nothing was sent to it. Close Submarine, open it again, and restart this AI app.".into(),
        });
    }
    let mut stream = BufReader::new(stream);
    match intro {
        Intro::Token(token) => channel::hello(&mut stream, token).await?,
        Intro::Connect(name) => channel::hello_connect(&mut stream, name).await?,
    }
    let (mut from_app, mut to_app) = tokio::io::split(stream);
    let up = async {
        let _ = tokio::io::copy(&mut input, &mut to_app).await;
        let _ = to_app.shutdown().await;
    };
    let down = async {
        let _ = tokio::io::copy(&mut from_app, &mut output).await;
        let _ = output.flush().await;
    };
    // The app closing ends the helper. The AI tool closing stdin ends it
    // too: once the app closes in turn (a socket passes the end of input on),
    // or after LAST_ANSWERS (a pipe can't).
    tokio::pin!(down);
    tokio::select! {
        _ = &mut down => {}
        _ = up => {
            let _ = tokio::time::timeout(LAST_ANSWERS, &mut down).await;
        }
    }
    Ok(())
}
