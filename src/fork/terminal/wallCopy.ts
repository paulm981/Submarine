import type { IBuffer, IBufferCell, Terminal } from '@xterm/xterm';

// ─────────────────────────────────────────────────────────────────────────────
// A Wall tile's first look (#331). A tile is a second view of a terminal,
// made when the Wall (Broadcast's screen) opens and closed when it's left,
// and it gets only the output that comes after it opens. So it starts with
// a copy of what the terminal's own xterm shows: its screen and recent
// scrollback, colours included, then carries on live. Done once, as the tile
// opens: nothing here runs per keystroke or per batch of output.
// ─────────────────────────────────────────────────────────────────────────────

/** The most lines of scrollback a tile copies, above the screen. */
export const COPY_SCROLLBACK = 1000;

/** The most output held for a tile while the copy waits for xterm to take
 *  in what came before it. Past it, the copy is dropped and the tile shows
 *  what's live, as before. */
export const HOLD_MAX = 1024 * 1024;

/** Each terminal's own xterm (not a tile), by terminal id. */
const owners = new Map<string, Terminal>();

/** A terminal's own xterm, for its tiles to copy. */
export const ownTerminal = (terminalId: string, term: Terminal) => { owners.set(terminalId, term); };

/** It went: only if it's still the one kept. */
export const forgetTerminal = (terminalId: string, term: Terminal) => {
  if (owners.get(terminalId) === term) owners.delete(terminalId);
};

/** The SGR that sets `cell`'s look, from nothing (it starts with a reset). */
export const cellLook = (cell: IBufferCell): string => {
  const p = ['0'];
  if (cell.isBold()) p.push('1');
  if (cell.isDim()) p.push('2');
  if (cell.isItalic()) p.push('3');
  if (cell.isUnderline()) p.push('4');
  if (cell.isBlink()) p.push('5');
  if (cell.isInverse()) p.push('7');
  if (cell.isInvisible()) p.push('8');
  if (cell.isStrikethrough()) p.push('9');
  if (cell.isOverline()) p.push('53');
  const colour = (palette: boolean, rgb: boolean, c: number, base: number, bright: number, ext: number) => {
    if (palette) p.push(c < 8 ? `${base + c}` : c < 16 ? `${bright + c - 8}` : `${ext};5;${c}`);
    else if (rgb) p.push(`${ext};2;${(c >> 16) & 255};${(c >> 8) & 255};${c & 255}`);
  };
  colour(cell.isFgPalette(), cell.isFgRGB(), cell.getFgColor(), 30, 90, 38);
  colour(cell.isBgPalette(), cell.isBgRGB(), cell.getBgColor(), 40, 100, 48);
  return `\x1b[${p.join(';')}m`;
};

/** What `buffer` shows, as output that draws it again: up to `scrollback`
 *  lines above the screen, the screen down to the cursor's line (the empty
 *  lines under it would only push the rest up), and the cursor on its
 *  column. A wrapped line goes on without a line break, so it wraps to the
 *  tile's own width. */
export const copyOf = (buffer: IBuffer, cols: number, scrollback = COPY_SCROLLBACK): string => {
  const last = buffer.baseY + buffer.cursorY;
  const first = Math.max(0, buffer.baseY - scrollback);
  const cell = buffer.getNullCell();
  const out: string[] = [];
  for (let y = first; y <= last; y++) {
    const line = buffer.getLine(y);
    if (!line) break;
    if (y > first && !line.isWrapped) out.push('\x1b[0m\r\n');
    // Trailing cells that hold nothing and have no look of their own are left
    // out: the line ends at its last written cell.
    let end = Math.min(line.length, cols);
    while (end > 0) {
      const c = line.getCell(end - 1, cell);
      if (!c || c.getChars() !== '' || !c.isAttributeDefault()) break;
      end--;
    }
    let look = '';
    for (let x = 0; x < end; x++) {
      const c = line.getCell(x, cell);
      // The second half of a wide character: drawn by the first.
      if (!c || c.getWidth() === 0) continue;
      const l = cellLook(c);
      if (l !== look) { out.push(l); look = l; }
      out.push(c.getChars() || ' ');
    }
  }
  out.push(`\x1b[0m\r${buffer.cursorX > 0 ? `\x1b[${buffer.cursorX}C` : ''}`);
  return out.join('');
};

/** The feed for a tile of `terminalId`: the copy first, then `live`. The
 *  copy is taken once the terminal's xterm has taken in what it was given
 *  before (an empty write's callback), so the copy has all of it and what
 *  comes after waits, in order, up to HOLD_MAX. With no terminal of its own
 *  to copy, it's `live` as it is. `gone` says the tile has closed. */
export const tileFeed = (
  terminalId: string,
  tile: Pick<Terminal, 'write'>,
  live: (data: Uint8Array) => void,
  gone: () => boolean,
  owner: Pick<Terminal, 'write' | 'buffer' | 'cols'> | undefined = owners.get(terminalId),
): ((data: Uint8Array) => void) => {
  if (!owner) return live;
  let held: Uint8Array[] | null = [];
  let heldBytes = 0;
  const release = () => {
    const h = held;
    held = null;
    if (!gone()) h?.forEach(live);
  };
  owner.write('', () => {
    if (held === null || gone()) return;
    try {
      tile.write(copyOf(owner.buffer.active, owner.cols));
    } catch { /* the copy is a nicety: live output still comes */ }
    release();
  });
  return (data) => {
    if (held === null) return live(data);
    heldBytes += data.length;
    if (heldBytes > HOLD_MAX) {
      release();
      live(data);
      return;
    }
    // A copy: the batch's buffer isn't the tile's to keep.
    held.push(data.slice());
  };
};
