import { Channel, invoke } from '@tauri-apps/api/core';

// ─────────────────────────────────────────────────────────────────────────────
// A terminal moving to a window of its own (#344, the original project's
// #434). The original project sends a terminal's output as events every
// window hears, and marks where the old window's part ends with an event.
// Here each terminal's output comes over a channel of the page that opened it
// (term_output.rs), so the line is an empty message on that channel, after
// all the output before it, and the window the terminal moves to takes it
// over with a channel of its own. TerminalView calls these in place of
// util/detach's holdTerminalOutput and releaseTerminalOutput.
// ─────────────────────────────────────────────────────────────────────────────

/** How long a move waits for the line; past it, it goes on (at worst a few
 *  bytes show twice or not at all), as the original project's does. */
const FENCE_WAIT_MS = 3000;

/** Who waits for the line in a terminal's output, by terminal id. */
const fences = new Map<string, () => void>();

/** A terminal's output channel got the empty message `terminal_output_hold`
 *  sends: all it was sent before has come (fork/terminal/hooks: outputChannel). */
export function fenceReached(terminalId: string) {
  fences.get(terminalId)?.();
}

/** The output stops coming here: the backend holds it from now on, and this
 *  waits for what came before to reach this page. */
export async function holdTerminalOutput(terminalId: string): Promise<void> {
  let reached: () => void = () => {};
  const fenced = new Promise<void>((resolve) => { reached = resolve; });
  fences.set(terminalId, reached);
  let timer = 0;
  try {
    // false: the terminal isn't running (its shell ended, or the connection
    // dropped), so there's no output to wait for.
    if (!await invoke<boolean>('terminal_output_hold', { terminalId })) return;
    await Promise.race([fenced, new Promise<void>((resolve) => { timer = window.setTimeout(resolve, FENCE_WAIT_MS); })]);
  } finally {
    window.clearTimeout(timer);
    if (fences.get(terminalId) === reached) fences.delete(terminalId);
  }
}

/** A move that broke off: what was held comes back to the view it left. */
export const releaseTerminalOutput = (terminalId: string): Promise<boolean> =>
  invoke('terminal_output_release', { terminalId }).then(() => true, () => false);

/** The view a terminal moved to takes its output, over `onOutput`: what was
 *  held first, then the rest as it comes. */
export const takeTerminalOutput = (terminalId: string, onOutput: Channel<ArrayBuffer>): Promise<boolean> =>
  invoke('terminal_output_attach', { terminalId, onOutput }).then(() => true, (e) => {
    console.warn(`terminal ${terminalId}: its output didn't follow it here`, e);
    return false;
  });
