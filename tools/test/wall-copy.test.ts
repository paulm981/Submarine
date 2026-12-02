// A Wall tile's first look (#331): what the terminal shows, copied before
// the live output, so Broadcast's terminals aren't blank when you come back.

import { describe, expect, it } from "vitest";
import { Terminal } from "@xterm/xterm";
import { COPY_SCROLLBACK, HOLD_MAX, copyOf, tileFeed } from "../../src/fork/terminal/wallCopy";

/** An xterm that isn't on screen, after it has taken in `text`. */
const termWith = async (text: string, cols = 20, rows = 5) => {
  const t = new Terminal({ cols, rows, scrollback: 5000, allowProposedApi: true });
  await new Promise<void>((done) => t.write(text, done));
  return t;
};

/** What a terminal shows, line by line, trimmed. */
const lines = (t: Terminal) => {
  const b = t.buffer.active;
  return Array.from({ length: b.length }, (_, y) => b.getLine(y)!.translateToString(true)).join("\n").replace(/\n+$/, "");
};

describe("copyOf", () => {
  it("draws the screen and scrollback again, colours included, and the cursor where it was", async () => {
    const src = await termWith("one\r\n\x1b[1;31mred\x1b[0m plain\r\n\x1b[38;2;1;2;3mrgb\x1b[0m\r\n$ ls");
    const copy = copyOf(src.buffer.active, src.cols);
    const dst = await termWith(copy);
    expect(lines(dst)).toBe(lines(src));
    expect(lines(dst)).toBe("one\nred plain\nrgb\n$ ls");
    const red = dst.buffer.active.getLine(1)!.getCell(0)!;
    expect([!!red.isBold(), red.isFgPalette(), red.getFgColor()]).toEqual([true, true, 1]);
    expect(dst.buffer.active.getLine(1)!.getCell(4)!.isAttributeDefault()).toBe(true);
    const rgb = dst.buffer.active.getLine(2)!.getCell(0)!;
    expect([rgb.isFgRGB(), rgb.getFgColor()]).toEqual([true, (1 << 16) | (2 << 8) | 3]);
    expect([dst.buffer.active.cursorX, dst.buffer.active.cursorY]).toEqual([4, 3]);
  });

  it("keeps a wrapped line one line, and a wide character whole", async () => {
    const src = await termWith("x".repeat(25) + "\r\n界a");
    const dst = await termWith(copyOf(src.buffer.active, src.cols), 30);
    expect(lines(dst)).toBe("x".repeat(25) + "\n界a");
  });

  it("copies no more scrollback than COPY_SCROLLBACK", async () => {
    const many = Array.from({ length: COPY_SCROLLBACK + 50 }, (_, i) => `line ${i}`).join("\r\n");
    const src = await termWith(many);
    const copy = copyOf(src.buffer.active, src.cols);
    expect(copy).not.toContain("line 0\x1b");
    expect(copy).toContain(`line ${COPY_SCROLLBACK + 49}`);
    expect(copy.split("\r\n").length).toBeLessThanOrEqual(COPY_SCROLLBACK + 5);
  });
});

describe("tileFeed", () => {
  const bytes = (s: string) => new TextEncoder().encode(s);

  it("starts the tile with the copy, then what came meanwhile, in order, nothing twice", async () => {
    const owner = await termWith("before\r\n");
    const tile = await termWith("");
    const live = (d: Uint8Array) => tile.write(d);
    const feed = tileFeed("t", tile, live, () => false, owner);
    // Output after the tile opened: the owner takes it in after the copy.
    for (const s of ["after 1\r\n", "after 2\r\n"]) {
      feed(bytes(s));
      owner.write(bytes(s));
    }
    await new Promise<void>((done) => owner.write("", done));
    await new Promise<void>((done) => tile.write("", done));
    expect(lines(tile)).toBe("before\nafter 1\nafter 2");
    expect(lines(tile)).toBe(lines(owner));
  });

  it("is live output alone without a terminal to copy, or past HOLD_MAX", async () => {
    const got: string[] = [];
    const live = (d: Uint8Array) => got.push(new TextDecoder().decode(d));
    const tile = { write: () => { throw new Error("no copy"); } };
    tileFeed("none", tile, live, () => false, undefined)(bytes("a"));
    expect(got).toEqual(["a"]);

    let copied = false;
    const owner = { write: (_: string, done?: () => void) => { if (done) later = done; }, buffer: { active: {} as never }, cols: 20 };
    let later: () => void = () => {};
    const feed = tileFeed("t", { write: () => { copied = true; } }, live, () => false, owner as never);
    feed(bytes("held"));
    expect(got).toEqual(["a"]);
    feed(new Uint8Array(HOLD_MAX));
    expect(got.length).toBe(3);
    expect(got[1]).toBe("held");
    later();
    expect(copied).toBe(false);
  });

  it("writes nothing to a tile that closed before the copy", async () => {
    const owner = await termWith("x");
    let wrote = 0;
    let closed = false;
    const feed = tileFeed("t", { write: () => { wrote++; } }, () => { wrote++; }, () => closed, owner);
    feed(bytes("y"));
    closed = true;
    await new Promise<void>((done) => owner.write("", done));
    expect(wrote).toBe(0);
  });
});
