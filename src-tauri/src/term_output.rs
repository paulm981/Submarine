//! A terminal's output on its way to the page, over a binary channel.
//!
//! The original project sends a terminal's output as `terminal-output-{id}`
//! events: a base64 string in a JSON message that the webview evaluates as a
//! script. On Windows each of those scripts also passes through the window's
//! own thread, which handles its input too. Here each terminal has a
//! `Channel` instead (passed in by the page when it opens the terminal), and
//! a batch travels as raw bytes, fetched by the page rather than evaluated.
//!
//! What reaches the page is paced as in the original project
//! (ssh_manager::Outflow, with the page's `terminal_drawn` reports); this is
//! only the last step, the `flush` a pump hands each batch to.

use tauri::ipc::{Channel, InvokeResponseBody};

/// Hand `buf` to the page as one message; it's left empty.
pub fn send(terminal_id: &str, channel: &Channel<InvokeResponseBody>, buf: &mut Vec<u8>) {
    if buf.is_empty() {
        return;
    }
    crate::applog::count_output(terminal_id, buf.len());
    let _ = channel.send(InvokeResponseBody::Raw(std::mem::take(buf)));
}

// ─────────────────────────────────────────────────────────────────────────────
// A terminal's output, moving to another window (#344, for the original
// project's #434). A pump sends through its terminal's Sink, which knows
// where the terminal is shown now: the window it was opened in, another
// window that took it, or nowhere for a moment while it moves (held).
//
// Each message to a page goes through the one Rust Channel that page's
// channel came in as: Tauri numbers a Channel's messages itself, and the
// page takes them only in that order, so a second copy of the same channel
// would send messages the page never shows.
// ─────────────────────────────────────────────────────────────────────────────

/// At most this much output is held while a terminal moves. The pump holds
/// back the rest itself (ssh_manager::Outflow stops at what the page hasn't
/// drawn), so this is reached only by output that was already on its way.
static HELD_MAX: usize = 8 << 20;
/// A move not finished in this long goes back to the window it left: a
/// little before the original project's hold of the terminal's end
/// (ssh_manager::HOLD_EXPIRY) lets that go, so the end comes after.
static HOLD_FOR: std::time::Duration = std::time::Duration::from_secs(14);
/// A terminal's id is the page's own; longer than this isn't one.
static ID_MAX: usize = 128;

type Out = Channel<InvokeResponseBody>;

/// Which window shows a terminal.
enum Shown {
    /// The one it was opened in, on the channel it was opened with.
    Home,
    /// Another window, which took it with a channel of its own.
    Away { to: Out, window: String },
}

/// Where a terminal's output goes now.
enum Way {
    Shown(Shown),
    /// Held while the terminal moves, until a window takes it (`attach`) or
    /// the move is given up (`release`): then it goes `back`.
    Held { out: Vec<u8>, skipped: u64, back: Shown, generation: u64 },
}

/// One terminal's way out, shared by its Sink and the move commands.
struct Route {
    home: Out,
    way: std::sync::Mutex<Way>,
    /// The pump ended while the terminal was moving: the route stays, with
    /// what was held, until the move ends. Set and read under `way`'s lock.
    ended: std::sync::atomic::AtomicBool,
}

impl Route {
    fn lock(&self) -> std::sync::MutexGuard<'_, Way> {
        self.way.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    fn channel<'a>(&'a self, shown: &'a Shown) -> &'a Out {
        match shown {
            Shown::Home => &self.home,
            Shown::Away { to, .. } => to,
        }
    }
}

/// Where a pump sends its terminal's output: the page's channel it was
/// opened with, or wherever the terminal has moved to. Open one per pump;
/// it's let go of when the pump ends.
pub struct Sink {
    terminal_id: String,
    route: std::sync::Arc<Route>,
}

impl Sink {
    /// A pump for `terminal_id` starts, sending on `home`. A terminal opened
    /// again (a reconnect) starts afresh, in the window that opened it.
    pub fn open(terminal_id: &str, home: Out) -> Sink {
        let route = std::sync::Arc::new(Route { home, way: std::sync::Mutex::new(Way::Shown(Shown::Home)), ended: Default::default() });
        routes().write().unwrap_or_else(std::sync::PoisonError::into_inner).insert(terminal_id.to_string(), std::sync::Arc::clone(&route));
        Sink { terminal_id: terminal_id.to_string(), route }
    }

    /// Hand `buf` on as one message; it's left empty. The lock is held
    /// while it's sent, so a move's fence comes after it, never before.
    pub fn send(&self, buf: &mut Vec<u8>) {
        if buf.is_empty() {
            return;
        }
        let mut way = self.route.lock();
        match &mut *way {
            Way::Shown(shown) => send(&self.terminal_id, self.route.channel(shown), buf),
            Way::Held { out, skipped, .. } => {
                crate::applog::count_output(&self.terminal_id, buf.len());
                out.append(buf);
                if out.len() > HELD_MAX {
                    // The newest half stays, from a line's start; what's cut
                    // counts as drawn, or the pump would wait for it forever.
                    let mut cut = out.len() - HELD_MAX / 2;
                    if let Some(nl) = out[cut..].iter().position(|&b| b == b'\n') {
                        cut += nl + 1;
                    }
                    out.drain(..cut);
                    *skipped += cut as u64;
                    crate::ssh_manager::page_drew(&self.terminal_id, cut as u64);
                }
            }
        }
    }

    /// The pump's `flush`: this Sink, kept as long as the pump runs.
    pub fn into_flush(self) -> impl FnMut(&mut Vec<u8>) {
        move |buf| self.send(buf)
    }
}

impl Drop for Sink {
    fn drop(&mut self) {
        {
            let way = self.route.lock();
            if matches!(*way, Way::Held { .. }) {
                // Its last output is held: the move's end hands it on.
                self.route.ended.store(true, std::sync::atomic::Ordering::Relaxed);
                return;
            }
        }
        forget(&self.terminal_id, &self.route);
    }
}

/// Take `route` out of the map, unless a reconnect has put another there.
fn forget(terminal_id: &str, route: &std::sync::Arc<Route>) {
    let mut routes = routes().write().unwrap_or_else(std::sync::PoisonError::into_inner);
    if routes.get(terminal_id).is_some_and(|r| std::sync::Arc::ptr_eq(r, route)) {
        routes.remove(terminal_id);
    }
}

/// A move ended: if the pump had ended meanwhile, its route goes now.
fn forget_if_ended(terminal_id: &str, route: &std::sync::Arc<Route>) {
    if route.ended.load(std::sync::atomic::Ordering::Relaxed) {
        forget(terminal_id, route);
    }
}

/// Every running terminal's route, by its id.
fn routes() -> &'static std::sync::RwLock<std::collections::HashMap<String, std::sync::Arc<Route>>> {
    static ROUTES: std::sync::OnceLock<std::sync::RwLock<std::collections::HashMap<String, std::sync::Arc<Route>>>> = std::sync::OnceLock::new();
    ROUTES.get_or_init(Default::default)
}

/// A terminal's route; `None` when it isn't running (its shell ended, or
/// its connection dropped), which leaves nothing to move.
fn route(terminal_id: &str) -> Result<Option<std::sync::Arc<Route>>, String> {
    if terminal_id.len() > ID_MAX {
        return Err("not a terminal".into());
    }
    let routes = routes().read().unwrap_or_else(std::sync::PoisonError::into_inner);
    Ok(routes.get(terminal_id).cloned())
}

fn next_generation() -> u64 {
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
    NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
}

/// What was held, to `to`: a note for what was cut first.
fn hand_over(out: Vec<u8>, skipped: u64, to: &Out) {
    if skipped > 0 {
        let note = format!("\x1b[0m\r\n\x1b[2m[{} KB of output skipped while the terminal moved]\x1b[0m\r\n", (skipped >> 10).max(1));
        let _ = to.send(InvokeResponseBody::Raw(note.into_bytes()));
    }
    if !out.is_empty() {
        let _ = to.send(InvokeResponseBody::Raw(out));
    }
}

/// Hold a terminal's output: `window`, which shows it, is giving it up. An
/// empty message on its channel marks the end of what that window gets.
/// Returns the hold's generation, which a release after `HOLD_FOR` checks,
/// or `None` when the terminal isn't running: nothing to hold, no line sent.
fn hold(terminal_id: &str, window: &str) -> Result<Option<u64>, String> {
    let Some(route) = route(terminal_id)? else { return Ok(None) };
    let mut way = route.lock();
    match &*way {
        Way::Held { .. } => return Err("the terminal is already moving".into()),
        Way::Shown(Shown::Away { window: w, .. }) if w != window => return Err("this window isn't the one showing the terminal".into()),
        Way::Shown(shown) => {
            let _ = route.channel(shown).send(InvokeResponseBody::Raw(Vec::new()));
        }
    }
    let generation = next_generation();
    let back = match std::mem::replace(&mut *way, Way::Shown(Shown::Home)) {
        Way::Shown(back) => back,
        held @ Way::Held { .. } => {
            *way = held;
            return Err("the terminal is already moving".into());
        }
    };
    *way = Way::Held { out: Vec::new(), skipped: 0, back, generation };
    Ok(Some(generation))
}

/// `window` takes a terminal that's moving to it, with a channel of its own
/// (`to`): what was held goes there first, then the rest as it comes. A
/// terminal that isn't held any more (its hold ran out before the window
/// was ready) is taken over all the same: the window it left has let go of
/// its view. One that isn't running has nothing to take.
fn attach(terminal_id: &str, window: &str, to: Out) -> Result<(), String> {
    let Some(route) = route(terminal_id)? else { return Ok(()) };
    {
        let mut way = route.lock();
        if let Way::Held { out, skipped, .. } = &mut *way {
            hand_over(std::mem::take(out), *skipped, &to);
        }
        *way = Way::Shown(Shown::Away { to, window: window.to_string() });
    }
    forget_if_ended(terminal_id, &route);
    Ok(())
}

/// The move didn't happen: the window it was leaving gets it back, with
/// what was held. With `generation`, only if that hold is the one still on
/// (an expired hold's timer must not end a later one).
fn release(terminal_id: &str, generation: Option<u64>) -> bool {
    let Ok(Some(route)) = route(terminal_id) else { return false };
    {
        let mut way = route.lock();
        let Way::Held { generation: g, .. } = &*way else { return false };
        if generation.is_some_and(|want| want != *g) {
            return false;
        }
        let Way::Held { out, skipped, back, .. } = std::mem::replace(&mut *way, Way::Shown(Shown::Home)) else { return false };
        hand_over(out, skipped, route.channel(&back));
        *way = Way::Shown(back);
    }
    forget_if_ended(terminal_id, &route);
    true
}

/// A window is gone (closed, or lost): a terminal it showed, or was to get
/// back, goes to the window it was opened in again.
#[cfg(desktop)]
pub(crate) fn window_gone(window: &str) {
    let routes: Vec<_> = routes().read().unwrap_or_else(std::sync::PoisonError::into_inner).values().cloned().collect();
    for route in routes {
        let mut way = route.lock();
        let shown = match &mut *way {
            Way::Shown(shown) | Way::Held { back: shown, .. } => shown,
        };
        if matches!(shown, Shown::Away { window: w, .. } if w == window) {
            *shown = Shown::Home;
        }
    }
}


/// The window showing a terminal gives it up (#344): its output is held until
/// another window takes it (`terminal_output_attach`), or comes back here
/// after `HOLD_FOR`. An empty message on this window's channel for the
/// terminal marks where its part ends.
///
/// The terminal's end (`terminal-closed`) waits too, in the original
/// project's hold (ssh_manager::hold_terminal), and goes after the output.
///
/// Answers whether the line was sent. A terminal that isn't running has no
/// output to hold, so the page doesn't wait for one.
#[tauri::command]
pub(crate) async fn terminal_output_hold(app: tauri::AppHandle, webview: tauri::Webview, terminal_id: String) -> Result<bool, String> {
    // Their hold first: a pump that ends from here on can't send its end
    // ahead of the output held below.
    crate::ssh_manager::hold_terminal(&app, &terminal_id);
    let generation = match hold(&terminal_id, webview.label()) {
        Ok(Some(generation)) => generation,
        Ok(None) => return Ok(false),
        Err(e) => {
            crate::ssh_manager::release_terminal(&app, &terminal_id);
            return Err(e);
        }
    };
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(HOLD_FOR).await;
        if release(&terminal_id, Some(generation)) {
            crate::ssh_manager::release_terminal(&app, &terminal_id);
        }
    });
    Ok(true)
}

/// A window takes a terminal that's moving to it (#344), with a channel of
/// its own for the terminal's output from here on.
#[tauri::command]
pub(crate) async fn terminal_output_attach(app: tauri::AppHandle, webview: tauri::Webview, terminal_id: String, on_output: Out) -> Result<(), String> {
    let taken = attach(&terminal_id, webview.label(), on_output);
    crate::ssh_manager::release_terminal(&app, &terminal_id);
    taken
}

/// A move that didn't happen: the window that gave the terminal up gets it
/// back (#344).
#[tauri::command]
pub(crate) async fn terminal_output_release(app: tauri::AppHandle, terminal_id: String) {
    release(&terminal_id, None);
    crate::ssh_manager::release_terminal(&app, &terminal_id);
}

/// Paces a terminal's output to the page as an SSH terminal's is (Outflow),
/// for one whose output comes from elsewhere: a shell on this computer
/// (local_term.rs), read on threads of its own. Each batch comes through
/// `batches`; an empty one, or the senders going, ends it: what's left goes
/// and `after` runs.
pub async fn pace(
    terminal_id: String,
    channel: Channel<InvokeResponseBody>,
    mut batches: tokio::sync::mpsc::UnboundedReceiver<Vec<u8>>,
    after: impl FnOnce(),
) {
    use crate::ssh_manager::{page_end, page_start, Outflow};
    let page = page_start(&terminal_id);
    let mut flow = Outflow::default();
    let mut flush = Sink::open(&terminal_id, channel).into_flush();
    let park = || tokio::time::Instant::now() + std::time::Duration::from_secs(24 * 3600);
    let timer = tokio::time::sleep_until(park());
    tokio::pin!(timer);
    let mut out: Vec<u8> = Vec::new();
    loop {
        tokio::select! {
            batch = batches.recv() => match batch {
                Some(mut b) if !b.is_empty() => {
                    out.append(&mut b);
                    let next = if flow.send(&mut out, &page, &mut flush) { park() } else { flow.wait_until() };
                    timer.as_mut().reset(next);
                }
                _ => break,
            },
            _ = &mut timer => {
                let next = if flow.send(&mut out, &page, &mut flush) { park() } else { flow.wait_until() };
                timer.as_mut().reset(next);
            }
            // The page drew some, or keys were typed (local_term's writes:
            // ssh_manager::page_keys).
            _ = page.news.notified() => {
                if page.take_typed() {
                    flow.typed(&page);
                }
                if page.take_interrupt() {
                    flow.interrupted(&mut out, &page);
                }
                if flow.holds() {
                    let next = if flow.send(&mut out, &page, &mut flush) { park() } else { flow.wait_until() };
                    timer.as_mut().reset(next);
                }
            }
        }
    }
    flow.finish(&mut out, &page, &mut flush);
    page_end(&terminal_id, &page);
    after();
}

/// A typed key's echo, or a prompt: output this small, after nothing went
/// to the page for a flush window, goes at once (#234). Waiting the window
/// for more made every key's echo 8 ms late. More than this is the start of
/// a longer answer or a screen being redrawn, which still waits for the
/// rest, so it's drawn in one piece.
pub(crate) const AT_ONCE_MAX: usize = 1024;

/// How long a batch that starts now with `first` bytes waits for more, when
/// the batch before it went out `since_last` ago (None: there was none).
/// Never two batches within the pump's flush `window`, so a firehose still
/// sends the page no more than one each window.
pub(crate) fn flush_wait(window: std::time::Duration, since_last: Option<std::time::Duration>, first: usize) -> std::time::Duration {
    match since_last {
        Some(since) if since < window => window - since,
        _ if first <= AT_ONCE_MAX => std::time::Duration::ZERO,
        _ => window,
    }
}

/// When a pump last handed the page a batch, for `flush_wait`: an SSH
/// terminal's echo goes at once too (ssh_manager::pty_pump).
#[derive(Default)]
pub(crate) struct EchoClock {
    // Held only to read or set it, never across an await: the pump's future
    // moves between threads, which a Cell couldn't.
    last: std::sync::Mutex<Option<tokio::time::Instant>>,
}

impl EchoClock {
    /// `flush`, noting when each batch goes.
    pub(crate) fn watch<'a>(&'a self, mut flush: impl FnMut(&mut Vec<u8>) + 'a) -> impl FnMut(&mut Vec<u8>) + 'a {
        move |buf: &mut Vec<u8>| {
            if !buf.is_empty() {
                *self.last.lock().unwrap_or_else(|p| p.into_inner()) = Some(tokio::time::Instant::now());
            }
            flush(buf)
        }
    }

    /// When a batch that starts now with `first` bytes goes, with the
    /// pump's flush `window`.
    pub(crate) fn deadline(&self, window: std::time::Duration, first: usize) -> tokio::time::Instant {
        let now = tokio::time::Instant::now();
        let last = *self.last.lock().unwrap_or_else(|p| p.into_inner());
        now + flush_wait(window, last.map(|at| now.saturating_duration_since(at)), first)
    }
}

#[cfg(test)]
mod move_tests {
    use super::*;
    use std::sync::{Arc, Mutex};

    type Got = Arc<Mutex<Vec<Vec<u8>>>>;

    /// A page's channel, and what it was sent.
    fn window() -> (Out, Got) {
        let got: Got = Arc::new(Mutex::new(Vec::new()));
        let sink = got.clone();
        let channel = Out::new(move |body| {
            if let InvokeResponseBody::Raw(b) = body {
                sink.lock().unwrap().push(b);
            }
            Ok(())
        });
        (channel, got)
    }

    fn pump(sink: &Sink, text: &str) {
        sink.send(&mut text.as_bytes().to_vec());
    }

    fn texts(got: &Got) -> Vec<String> {
        got.lock().unwrap().iter().map(|b| String::from_utf8_lossy(b).into_owned()).collect()
    }

    // #344: the old window gets all it was sent, then the fence; the new one
    // gets what was held, then the rest as it comes.
    #[test]
    fn a_held_terminal_goes_on_in_the_window_that_takes_it() {
        let (home, home_got) = window();
        let (new, new_got) = window();
        let sink = Sink::open("move-attach", home);
        pump(&sink, "a");
        hold("move-attach", "main").unwrap();
        pump(&sink, "b");
        pump(&sink, "c");
        assert_eq!(texts(&home_got), ["a", ""], "everything before the fence, nothing after");
        attach("move-attach", "detached-1", new.clone()).unwrap();
        pump(&sink, "d");
        assert_eq!(texts(&new_got), ["bc", "d"]);
        assert_eq!(texts(&home_got), ["a", ""]);
        // A window that comes after the hold ran out takes it over all the same.
        let (late, late_got) = window();
        attach("move-attach", "detached-2", late).unwrap();
        pump(&sink, "e");
        assert_eq!(texts(&late_got), ["e"]);
        assert_eq!(texts(&new_got), ["bc", "d"]);
    }

    // #344: a move that didn't happen gives the window it all back.
    #[test]
    fn a_move_let_go_of_goes_back_where_it_was() {
        let (home, home_got) = window();
        let sink = Sink::open("move-release", home);
        hold("move-release", "main").unwrap();
        pump(&sink, "b");
        release("move-release", None);
        pump(&sink, "c");
        assert_eq!(texts(&home_got), ["", "b", "c"]);
    }

    // #344: the timer of a hold that's over ends nothing.
    #[test]
    fn an_old_holds_timer_doesnt_end_a_later_one() {
        let (home, home_got) = window();
        let (new, new_got) = window();
        let sink = Sink::open("move-generation", home);
        let first = hold("move-generation", "main").unwrap();
        release("move-generation", first);
        let second = hold("move-generation", "main").unwrap();
        pump(&sink, "x");
        release("move-generation", first);
        assert_eq!(texts(&home_got), ["", ""], "still held");
        attach("move-generation", "detached-1", new).unwrap();
        release("move-generation", second);
        assert_eq!(texts(&new_got), ["x"]);
    }

    // #344: out and back: each window's channel is sent to only through the
    // one it gave, and only the window showing the terminal can give it up.
    #[test]
    fn a_terminal_moves_out_and_back() {
        let (home, home_got) = window();
        let (away, away_got) = window();
        let (back, back_got) = window();
        let sink = Sink::open("move-back", home);
        hold("move-back", "main").unwrap();
        attach("move-back", "detached-1", away).unwrap();
        pump(&sink, "there");
        assert!(hold("move-back", "main").is_err(), "only the window showing it can give it up");
        hold("move-back", "detached-1").unwrap();
        assert!(hold("move-back", "detached-1").is_err(), "already moving");
        pump(&sink, "moving");
        attach("move-back", "main", back).unwrap();
        pump(&sink, "home");
        assert_eq!(texts(&home_got), [""]);
        assert_eq!(texts(&away_got), ["there", ""]);
        assert_eq!(texts(&back_got), ["moving", "home"]);
    }

    // #344: a window that's gone gives its terminals back to the window
    // they were opened in, also one that was on its way back to it.
    #[test]
    #[cfg(desktop)]
    fn a_window_gone_gives_its_terminals_back() {
        let (home, home_got) = window();
        let (away, _) = window();
        let sink = Sink::open("move-gone", home);
        hold("move-gone", "main").unwrap();
        attach("move-gone", "detached-7", away).unwrap();
        window_gone("detached-7");
        pump(&sink, "after");
        hold("move-gone", "main").unwrap();
        release("move-gone", None);
        assert_eq!(texts(&home_got), ["", "after", ""]);

        let (away, _) = window();
        hold("move-gone", "main").unwrap();
        attach("move-gone", "detached-8", away).unwrap();
        hold("move-gone", "detached-8").unwrap();
        pump(&sink, "held");
        window_gone("detached-8");
        release("move-gone", None);
        assert_eq!(texts(&home_got), ["", "after", "", "", "held"]);
    }

    // #344: a terminal opened again (a reconnect) starts afresh; the pump
    // that ended doesn't take the new one's route with it.
    #[test]
    fn a_terminal_opened_again_starts_afresh() {
        let (first, _) = window();
        let (again, again_got) = window();
        let old = Sink::open("move-reopened", first);
        hold("move-reopened", "main").unwrap();
        let sink = Sink::open("move-reopened", again);
        drop(old);
        hold("move-reopened", "main").unwrap();
        release("move-reopened", None);
        pump(&sink, "fresh");
        assert_eq!(texts(&again_got), ["", "fresh"]);
        drop(sink);
        assert_eq!(hold("move-reopened", "main"), Ok(None), "closed: nothing to hold");
        let (late, late_got) = window();
        assert_eq!(attach("move-reopened", "detached-1", late), Ok(()), "nor to take");
        assert!(texts(&late_got).is_empty());
        assert!(hold(&"x".repeat(ID_MAX + 1), "main").is_err());
    }

    // #344: a pump that ends while its terminal moves (the shell exited, the
    // connection dropped) leaves what it sent last for the window that takes
    // it; then the route goes. The same when the move is let go of.
    #[test]
    fn output_held_when_the_pump_ends_still_arrives() {
        let (home, _) = window();
        let (new, new_got) = window();
        let sink = Sink::open("move-ended", home);
        hold("move-ended", "main").unwrap();
        pump(&sink, "last words");
        drop(sink);
        attach("move-ended", "detached-1", new).unwrap();
        assert_eq!(texts(&new_got), ["last words"]);
        assert_eq!(hold("move-ended", "detached-1"), Ok(None), "gone once it's handed on");

        let (home, home_got) = window();
        let sink = Sink::open("move-ended", home);
        hold("move-ended", "main").unwrap();
        pump(&sink, "bye");
        drop(sink);
        assert!(release("move-ended", None));
        assert_eq!(texts(&home_got), ["", "bye"]);
        assert_eq!(hold("move-ended", "main"), Ok(None));
    }

    // #344: held output has a limit: the newest half stays, from a line's
    // start, with a note for what was cut.
    #[test]
    fn held_output_keeps_its_newest_within_the_limit() {
        let (home, _) = window();
        let (new, new_got) = window();
        let sink = Sink::open("move-cap", home);
        hold("move-cap", "main").unwrap();
        let line = format!("{}\n", "x".repeat(1023));
        for _ in 0..(HELD_MAX / line.len() + 10) {
            pump(&sink, &line);
        }
        pump(&sink, "end\n");
        attach("move-cap", "detached-1", new).unwrap();
        let got = new_got.lock().unwrap();
        assert_eq!(got.len(), 2);
        assert!(String::from_utf8_lossy(&got[0]).contains("of output skipped while the terminal moved"));
        assert!(got[1].len() <= HELD_MAX, "{}", got[1].len());
        assert!(got[1].starts_with(b"x") && got[1].ends_with(b"end\n"), "whole lines, the newest");
    }

    // #344: a pump sending all the while: the old window's part, then the
    // new window's, is all of it once, in order, and the fence is where the
    // old window's part ends.
    #[test]
    fn output_sent_during_a_move_arrives_once_in_order() {
        let (home, home_got) = window();
        let (new, new_got) = window();
        let sink = Sink::open("move-race", home);
        let pumping = std::thread::spawn(move || {
            for i in 0..20_000u32 {
                sink.send(&mut format!("{i},").into_bytes());
            }
            sink
        });
        std::thread::sleep(std::time::Duration::from_millis(1));
        hold("move-race", "main").unwrap();
        std::thread::sleep(std::time::Duration::from_millis(1));
        attach("move-race", "detached-1", new).unwrap();
        let _sink = pumping.join().unwrap();
        let old = home_got.lock().unwrap();
        let fence = old.iter().position(Vec::is_empty).expect("a fence");
        assert_eq!(fence, old.len() - 1, "nothing after the fence");
        let mut all: Vec<u8> = old.concat();
        all.extend(new_got.lock().unwrap().concat());
        let want: String = (0..20_000u32).map(|i| format!("{i},")).collect();
        assert_eq!(String::from_utf8(all).unwrap(), want);
    }
}

#[cfg(test)]
mod tests {
    /// An SSH terminal's echo goes at once too (#234): counted on a paused
    /// clock, so it can't fail on a busy machine.
    #[tokio::test(start_paused = true)]
    async fn an_ssh_echo_goes_at_once_and_a_flood_still_waits_the_window() {
        use std::time::Duration;
        let window = Duration::from_millis(8);
        let echo = super::EchoClock::default();
        let now = tokio::time::Instant::now();
        // Nothing went yet: a key's echo goes now; the start of a screenful waits.
        assert_eq!(echo.deadline(window, 1), now);
        assert_eq!(echo.deadline(window, 16 * 1024), now + window);
        // A batch goes: for a window, the next one waits out the rest of it.
        let mut sent = Vec::new();
        let mut flush = echo.watch(|b: &mut Vec<u8>| sent.push(std::mem::take(b)));
        flush(&mut b"x".to_vec());
        flush(&mut Vec::new()); // nothing to send isn't a batch
        drop(flush);
        assert_eq!(sent.len(), 2);
        tokio::time::advance(Duration::from_millis(3)).await;
        assert_eq!(echo.deadline(window, 1), tokio::time::Instant::now() + Duration::from_millis(5));
        // Quiet for a window: small output goes at once again.
        tokio::time::advance(window).await;
        assert_eq!(echo.deadline(window, 1024), tokio::time::Instant::now());
    }

    /// The SSH pump's one-line hooks (ssh_manager::pty_pump): a sync that
    /// drops one fails here.
    #[test]
    fn the_hooks_are_in_place() {
        crate::fork_hooks::assert_hooks(
            "ssh_manager.rs",
            include_str!("ssh_manager.rs"),
            &[
                ("pty_pump", "let echo = crate::term_output::EchoClock::default();", 1),
                ("pty_pump", "let mut flush = echo.watch(&mut flush);", 1),
                ("pty_pump", "flush_timer.as_mut().reset(echo.deadline(FLUSH_WINDOW, out_buf.len()));", 1),
                ("run_pty_pump", "crate::term_output::Sink::open(&terminal_id, on_output).into_flush()", 1),
            ],
        );
        crate::fork_hooks::assert_hooks(
            "detach.rs",
            include_str!("detach.rs"),
            &[("destroyed", "crate::term_output::window_gone(label);", 1)],
        );
        crate::fork_hooks::assert_hooks(
            "lib.rs",
            include_str!("lib.rs"),
            &[("", "term_output::terminal_output_hold, term_output::terminal_output_attach, term_output::terminal_output_release,", 1)],
        );
        crate::fork_hooks::assert_hooks(
            "telnet.rs",
            include_str!("telnet.rs"),
            &[("run_pump", "let mut flush = crate::term_output::Sink::open(&terminal_id, on_output).into_flush();", 1)],
        );
    }

    use super::*;
    use std::sync::{Arc, Mutex};

    #[test]
    fn a_batch_goes_as_raw_bytes_and_leaves_the_buffer_empty() {
        let got = Arc::new(Mutex::new(Vec::new()));
        let seen = Arc::clone(&got);
        let channel = Channel::new(move |body| {
            if let InvokeResponseBody::Raw(b) = body {
                seen.lock().unwrap().push(b);
            }
            Ok(())
        });
        let mut buf = b"hello".to_vec();
        send("t-send", &channel, &mut buf);
        assert!(buf.is_empty());
        // Nothing to send sends nothing.
        send("t-send", &channel, &mut buf);
        assert_eq!(*got.lock().unwrap(), vec![b"hello".to_vec()]);
    }

    /// What a shell wrote reaches the page in order, all of it once the page
    /// draws, and the end comes after the last of it.
    #[tokio::test]
    async fn paced_output_arrives_whole_then_ends() {
        let got = Arc::new(Mutex::new(Vec::new()));
        let seen = Arc::clone(&got);
        let id = "t-pace";
        let channel = Channel::new(move |body| {
            if let InvokeResponseBody::Raw(b) = body {
                // The page draws what it gets.
                crate::ssh_manager::page_drew("t-pace", b.len() as u64);
                seen.lock().unwrap().extend_from_slice(&b);
            }
            Ok(())
        });
        let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
        let ended = Arc::new(Mutex::new(false));
        let end = Arc::clone(&ended);
        let pump = tokio::spawn(pace(id.into(), channel, rx, move || *end.lock().unwrap() = true));
        let mut want = Vec::new();
        for i in 0..64u8 {
            let b = vec![i; 200 << 10];
            want.extend_from_slice(&b);
            tx.send(b).unwrap();
        }
        tx.send(Vec::new()).unwrap();
        pump.await.unwrap();
        assert!(*ended.lock().unwrap());
        assert_eq!(got.lock().unwrap().len(), want.len());
        assert!(*got.lock().unwrap() == want, "in order, nothing cut");
    }

    /// Ctrl+C typed into a Home terminal behind on a flood cuts what waits,
    /// as in an SSH terminal (local_term's writes go to page_keys).
    #[tokio::test(start_paused = true)]
    async fn ctrl_c_cuts_what_waits_for_the_page() {
        let id = "t-pace-ctrl-c";
        let got = Arc::new(Mutex::new(Vec::new()));
        let seen = Arc::clone(&got);
        let channel = Channel::new(move |body| {
            if let InvokeResponseBody::Raw(b) = body {
                seen.lock().unwrap().extend_from_slice(&b);
            }
            Ok(())
        });
        let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
        let pump = tokio::spawn(pace(id.into(), channel, rx, || {}));
        let settle = || async {
            for _ in 0..20 {
                tokio::task::yield_now().await;
            }
        };
        tx.send(b"hello\n".to_vec()).unwrap();
        settle().await;
        crate::ssh_manager::page_drew(id, 6);
        // 16 MB of lines while the page draws nothing more.
        let lines: Vec<u8> = (0..1_600_000u32).flat_map(|i| format!("line {i:05}\n").into_bytes()).collect();
        for part in lines.chunks(256 << 10) {
            tx.send(part.to_vec()).unwrap();
        }
        settle().await;
        crate::ssh_manager::page_keys(id, b"\x03");
        settle().await;
        let drawn = got.lock().unwrap().len() as u64;
        crate::ssh_manager::page_drew(id, drawn - 6);
        tx.send(Vec::new()).unwrap();
        pump.await.unwrap();
        let shown = String::from_utf8_lossy(&got.lock().unwrap()).into_owned();
        assert!(shown.contains("of output skipped"), "what waited was cut");
        assert!(shown.len() < 6 + lines.len(), "not all of it went to the page");
        assert!(shown.trim_end().ends_with("line 1599999"), "the newest lines are kept");
    }

    // ── Speed ─────────────────────────────────────────────────────────

    /// Made-up output, the same every time: log lines with a colored word in
    /// each (`colored`), or plain ones.
    fn lines(bytes: usize, colored: bool) -> Vec<u8> {
        let mut out = Vec::with_capacity(bytes + 128);
        let mut i = 0u32;
        while out.len() < bytes {
            let level = if colored { "\x1b[1;32mINFO\x1b[0m" } else { "INFO" };
            out.extend_from_slice(format!("2026-11-07 10:41:{:02} {level} api request {i} handled from 192.0.2.{} in {} ms\r\n", i % 60, i % 250, i % 900).as_bytes());
            i += 1;
        }
        out
    }

    /// What the backend does to a megabyte of output on its way to the page:
    /// the filter (term_filter.rs), in reads the size SSH hands them over,
    /// and the batch to the channel. Returns megabytes a second, the best of
    /// `tries` (a busy machine slows some of them, never all).
    fn megabytes_a_second(data: &[u8], tries: u32) -> f64 {
        let channel = Channel::new(|_| Ok(()));
        let mut best = f64::MAX;
        for _ in 0..tries {
            let mut limiter = crate::term_filter::CsiLimiter::default();
            limiter.set_size(120, 40);
            let mut out = Vec::new();
            let mut passed = 0;
            let t = std::time::Instant::now();
            for read in data.chunks(32 * 1024) {
                limiter.filter(read, &mut out);
                if out.len() >= 256 * 1024 {
                    passed += out.len();
                    send("t-speed", &channel, &mut out);
                }
            }
            passed += out.len();
            send("t-speed", &channel, &mut out);
            best = best.min(t.elapsed().as_secs_f64());
            assert_eq!(passed, data.len(), "real output passes whole");
        }
        data.len() as f64 / (1024.0 * 1024.0) / best
    }

    /// A budget for the backend's work on output, about a tenth of
    /// what it does today, so only a change that makes it many times slower
    /// fails, never a busy machine: an unoptimized build (as the tests are)
    /// does about 220 MB/s of plain lines and 135 of colored ones on a slow
    /// machine; a release build 2000 and 870. The page draws 5 to 15 MB/s,
    /// so while this passes the backend isn't what's slow.
    #[test]
    fn filtering_and_sending_output_stays_fast() {
        let plain = megabytes_a_second(&lines(4 << 20, false), 5);
        let colored = megabytes_a_second(&lines(4 << 20, true), 5);
        println!("plain {plain:.0} MB/s, colored {colored:.0} MB/s");
        assert!(plain >= PLAIN_MB_S, "plain output: {plain:.0} MB/s, under the budget of {PLAIN_MB_S}");
        assert!(colored >= COLORED_MB_S, "colored output: {colored:.0} MB/s, under the budget of {COLORED_MB_S}");
    }
    const PLAIN_MB_S: f64 = 20.0;
    const COLORED_MB_S: f64 = 12.0;
}
