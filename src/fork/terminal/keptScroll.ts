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
// burst of scrolling), and selecting with the mouse works as before. Typing
// isn't touched: this runs only on a wheel event.
// ─────────────────────────────────────────────────────────────────────────────

/** The most lines one call asks for (MAX_SCROLL in keep_session.rs). */
export const SCROLL_MAX = 500;

/** Terminals kept in tmux, by the backend's word (KEPT_EVENT). */
const inTmux = new Set<string>();
let listening = false;

/** Hear which terminals are kept in tmux, once, before any opens. */
export const hearKept = () => {
  if (listening) return;
  listening = true;
  listen<KeptNews>(KEPT_EVENT, (e) => {
    const { terminalId, kept, tool } = e.payload;
    if (kept && tool === 'tmux') inTmux.add(terminalId);
    else inTmux.delete(terminalId);
  }).catch(() => { listening = false; });
};

/** For the tests: a terminal kept in tmux, or not. */
export const markInTmux = (terminalId: string, on: boolean) => {
  if (on) inTmux.add(terminalId);
  else inTmux.delete(terminalId);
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
 *  while a call is out is added up and goes in the next. After a call fails
 *  (tmux too old, the session gone), `off`: the terminal has the wheel back. */
export const tmuxScroller = (send: (lines: number) => Promise<unknown>) => {
  let pending = 0;
  let busy = false;
  let off = false;
  const flush = () => {
    if (busy || off || pending === 0) return;
    const lines = pending;
    pending = 0;
    busy = true;
    send(lines).then(
      () => { busy = false; flush(); },
      () => { busy = false; off = true; pending = 0; },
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

/** The terminal's wheel handler (xterm's attachCustomWheelEventHandler):
 *  false where the wheel went to tmux, so xterm doesn't send arrow keys. */
export const keptWheel = (terminalId: string, term: Terminal) => {
  hearKept();
  const scroller = tmuxScroller((lines) => invoke('keep_session_scroll', { terminalId, lines }));
  const rest = { px: 0 };
  return (ev: WheelEvent): boolean => {
    if (scroller.off || !wheelsTmux(terminalId, term, ev)) return true;
    const cellHeight = (term.element?.clientHeight ?? 0) / Math.max(1, term.rows);
    const lines = wheelLines(ev, cellHeight, term.rows, rest);
    if (lines !== 0) scroller.add(lines);
    ev.preventDefault();
    return false;
  };
};
