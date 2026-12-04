import type { Terminal } from '@xterm/xterm';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { KEPT_EVENT, type KeptNews } from '../../util/keepSession';

// ─────────────────────────────────────────────────────────────────────────────
// The wheel in a terminal kept between connections (#334). Its shell runs in
// tmux on the server, which draws its own screen: what scrolled off is in
// tmux's history, not xterm's, and with tmux's mouse off xterm sends the
// wheel on as ↑ and ↓, so it went through the shell's command history. Here
// the wheel asks tmux to scroll instead (keep_session_scroll, one call per
// burst of scrolling), and selecting with the mouse works as before.
//
// Scrolled back, tmux is in its copy mode, which takes every key. So the
// first key typed then leaves it first (`leaveFirst`), and the keys go to the
// shell after, in order. The typing path pays one Set lookup for this.
// ─────────────────────────────────────────────────────────────────────────────

/** The most lines one call asks for (MAX_SCROLL in keep_session.rs). */
export const SCROLL_MAX = 500;

/** The most typed bytes held while copy mode ends; past it they go on as
 *  they come (tmux takes them, as it would without this). */
export const HELD_MAX = 64 * 1024;

/** What keep_session_scroll answers. */
export type Scrolled = { supported: boolean; copyMode: boolean };

/** Terminals kept in tmux, by the backend's word (KEPT_EVENT). */
const inTmux = new Set<string>();
/** Terminals whose tmux is in copy mode because the wheel put it there. */
const inCopyMode = new Set<string>();
/** When a terminal not known to be in tmux was last asked about. */
const askedAt = new Map<string, number>();
let listening = false;

/** Hear which terminals are kept in tmux, once, before any opens. */
export const hearKept = () => {
  if (listening) return;
  listening = true;
  listen<KeptNews>(KEPT_EVENT, (e) => {
    const { terminalId, kept, tool } = e.payload;
    if (kept && tool === 'tmux') inTmux.add(terminalId);
    else inTmux.delete(terminalId);
    // A terminal that opens again starts at tmux's bottom.
    inCopyMode.delete(terminalId);
  }).catch(() => { listening = false; });
};

/** For the tests: a terminal kept in tmux, or not. */
export const markInTmux = (terminalId: string, on: boolean) => {
  if (on) inTmux.add(terminalId);
  else inTmux.delete(terminalId);
};

/** For the tests and the scroller: whether tmux is in copy mode. */
export const markCopyMode = (terminalId: string, on: boolean) => {
  if (on) inCopyMode.add(terminalId);
  else inCopyMode.delete(terminalId);
};

/** A terminal that opened before the page was listening isn't known to be
 *  in tmux: on a wheel over tmux's screen, ask the backend, at most every
 *  few seconds per terminal. */
const askIfKept = (terminalId: string, now = Date.now()) => {
  if ((askedAt.get(terminalId) ?? 0) > now - 5000) return;
  askedAt.set(terminalId, now);
  invoke<{ kept: boolean; tool?: string | null }>('keep_session_state', { terminalId })
    .then((s) => { if (s.kept && s.tool === 'tmux') inTmux.add(terminalId); }, () => {});
};

/** Whether the wheel goes to tmux: a terminal kept in tmux, showing tmux's
 *  screen (xterm's alternate one) with no program taking the mouse, and no
 *  key held that the wheel means something else with (Ctrl zooms). */
export const wheelsTmux = (
  terminalId: string,
  term: { buffer: { active: { type: string } }; modes: { mouseTrackingMode: string } },
  ev: Pick<WheelEvent, 'ctrlKey' | 'shiftKey' | 'metaKey' | 'altKey'>,
): boolean =>
  inTmux.has(terminalId)
  && term.buffer.active.type === 'alternate'
  && term.modes.mouseTrackingMode === 'none'
  && !ev.ctrlKey && !ev.shiftKey && !ev.metaKey && !ev.altKey;

/** A wheel event's lines, up positive, with what's left of a line carried
 *  in `rest` (pixels) to the next event. */
export const wheelLines = (
  ev: Pick<WheelEvent, 'deltaY' | 'deltaMode'>,
  cellHeight: number,
  rows: number,
  rest: { px: number },
): number => {
  const cell = cellHeight > 0 ? cellHeight : 16;
  const px = ev.deltaMode === 1 ? ev.deltaY * cell : ev.deltaMode === 2 ? ev.deltaY * cell * rows : ev.deltaY;
  rest.px += px;
  const lines = Math.trunc(rest.px / cell);
  rest.px -= lines * cell;
  return -lines;
};

/** Lines for one terminal, sent to `send` one call at a time: what comes
 *  while a call is out is added up and goes in the next. Each answer says
 *  whether tmux is in copy mode now (`onMode`). Where tmux can't scroll this
 *  way (`supported` false), `off`: the terminal has the wheel back. A call
 *  that fails (no connection just now) drops its lines and nothing else:
 *  the next wheel tries again. */
export const tmuxScroller = (send: (lines: number) => Promise<Scrolled>, onMode: (copyMode: boolean) => void = () => {}) => {
  let pending = 0;
  let busy = false;
  let off = false;
  const flush = () => {
    if (busy || off || pending === 0) return;
    const lines = pending;
    pending = 0;
    busy = true;
    send(lines).then(
      (r) => {
        busy = false;
        if (!r.supported) {
          off = true;
          pending = 0;
          onMode(false);
          return;
        }
        onMode(r.copyMode);
        flush();
      },
      () => { busy = false; pending = 0; },
    );
  };
  return {
    add: (lines: number) => {
      pending = Math.max(-SCROLL_MAX, Math.min(SCROLL_MAX, pending + lines));
      flush();
    },
    get off() { return off; },
  };
};

/** Keys typed while tmux is in copy mode, held until it has left it. */
const held = new Map<string, { bytes: number[][]; size: number }>();

/** The typing path's check (hooks.ts `write`): false, at once, unless the
 *  wheel left this terminal's tmux in copy mode. Then the keys are held,
 *  copy mode is left (`leave`), and they go to `write` in order after,
 *  whatever the answer: true, they're taken care of. */
export const leaveFirst = (
  terminalId: string,
  bytes: number[],
  write: (bytes: number[]) => void,
  leave: () => Promise<unknown> = () => invoke('keep_session_scroll', { terminalId, lines: 0 }),
): boolean => {
  if (!inCopyMode.has(terminalId)) return false;
  const waiting = held.get(terminalId);
  if (waiting) {
    if (waiting.size + bytes.length > HELD_MAX) return false;
    waiting.bytes.push(bytes);
    waiting.size += bytes.length;
    return true;
  }
  const q = { bytes: [bytes], size: bytes.length };
  held.set(terminalId, q);
  const done = () => {
    held.delete(terminalId);
    inCopyMode.delete(terminalId);
    for (const b of q.bytes) write(b);
  };
  leave().then(done, done);
  return true;
};

/** The terminal's wheel handler (xterm's attachCustomWheelEventHandler):
 *  false where the wheel went to tmux, so xterm doesn't send arrow keys. */
export const keptWheel = (terminalId: string, term: Terminal) => {
  hearKept();
  const scroller = tmuxScroller(
    (lines) => invoke<Scrolled>('keep_session_scroll', { terminalId, lines }),
    (on) => markCopyMode(terminalId, on),
  );
  const rest = { px: 0 };
  return (ev: WheelEvent): boolean => {
    if (scroller.off) return true;
    if (!wheelsTmux(terminalId, term, ev)) {
      if (!inTmux.has(terminalId) && term.buffer.active.type === 'alternate' && term.modes.mouseTrackingMode === 'none') askIfKept(terminalId);
      return true;
    }
    const cellHeight = (term.element?.clientHeight ?? 0) / Math.max(1, term.rows);
    const lines = wheelLines(ev, cellHeight, term.rows, rest);
    if (lines !== 0) scroller.add(lines);
    ev.preventDefault();
    return false;
  };
};
