// The wheel in a terminal kept between connections (#334): it scrolls
// tmux's history on the server, one call at a time, and gives the wheel
// back to the terminal where it can't.

import { describe, expect, it } from "vitest";
import { HELD_MAX, SCROLL_MAX, leaveFirst, markCopyMode, markInTmux, tmuxScroller, wheelLines, wheelsTmux, type Scrolled } from "../../src/fork/terminal/keptScroll";

const term = (buffer = "alternate", mouse = "none") => ({ buffer: { active: { type: buffer } }, modes: { mouseTrackingMode: mouse } });
const plain = { ctrlKey: false, shiftKey: false, metaKey: false, altKey: false };

describe("wheelsTmux", () => {
  it("is only a terminal kept in tmux, showing tmux's screen, with no program taking the mouse", () => {
    markInTmux("kept", true);
    expect(wheelsTmux("kept", term(), plain)).toBe(true);
    expect(wheelsTmux("other", term(), plain)).toBe(false);
    // Not tmux's screen (a plain shell's own scrollback) or tmux with its mouse on.
    expect(wheelsTmux("kept", term("normal"), plain)).toBe(false);
    expect(wheelsTmux("kept", term("alternate", "vt200"), plain)).toBe(false);
    // Ctrl zooms; the others are the terminal's own.
    for (const k of ["ctrlKey", "shiftKey", "metaKey", "altKey"]) expect(wheelsTmux("kept", term(), { ...plain, [k]: true })).toBe(false);
    markInTmux("kept", false);
    expect(wheelsTmux("kept", term(), plain)).toBe(false);
  });
});

describe("wheelLines", () => {
  it("turns pixels, lines and pages into lines, up positive, carrying what's left", () => {
    const rest = { px: 0 };
    expect(wheelLines({ deltaY: -100, deltaMode: 0 }, 20, 24, rest)).toBe(5);
    expect(wheelLines({ deltaY: 30, deltaMode: 0 }, 20, 24, rest)).toBe(-1);
    expect(rest.px).toBe(10);
    expect(wheelLines({ deltaY: 10, deltaMode: 0 }, 20, 24, rest)).toBe(-1);
    expect(wheelLines({ deltaY: -3, deltaMode: 1 }, 20, 24, { px: 0 })).toBe(3);
    expect(wheelLines({ deltaY: 1, deltaMode: 2 }, 20, 24, { px: 0 })).toBe(-24);
    // A tiny trackpad move adds up before it scrolls.
    const small = { px: 0 };
    expect([1, 2, 3, 4, 5].map(() => wheelLines({ deltaY: -5, deltaMode: 0 }, 20, 24, small))).toEqual([0, 0, 0, 1, 0]);
  });
});

describe("tmuxScroller", () => {
  const ok = (copyMode: boolean): Scrolled => ({ supported: true, copyMode });

  it("sends one call at a time, adding up what comes meanwhile, kept to SCROLL_MAX, and hears copy mode", async () => {
    const sent: number[] = [];
    const modes: boolean[] = [];
    const answers: ((r: Scrolled) => void)[] = [];
    const s = tmuxScroller((n) => { sent.push(n); return new Promise<Scrolled>((done) => answers.push(done)); }, (m) => modes.push(m));
    s.add(3);
    s.add(2);
    s.add(4);
    expect(sent).toEqual([3]);
    answers.shift()!(ok(true));
    await Promise.resolve();
    await Promise.resolve();
    expect(sent).toEqual([3, 6]);
    s.add(SCROLL_MAX * 3);
    answers.shift()!(ok(true));
    await Promise.resolve();
    await Promise.resolve();
    expect(sent).toEqual([3, 6, SCROLL_MAX]);
    answers.shift()!(ok(false));
    await Promise.resolve();
    expect(modes).toEqual([true, true, false]);
  });

  it("gives the wheel back only where tmux can't scroll this way", async () => {
    const s = tmuxScroller(() => Promise.resolve({ supported: false, copyMode: false }));
    s.add(1);
    await Promise.resolve();
    await Promise.resolve();
    expect(s.off).toBe(true);
  });

  it("keeps trying after a call that failed (no connection just then)", async () => {
    const sent: number[] = [];
    let fail = true;
    const s = tmuxScroller((n) => { sent.push(n); return fail ? Promise.reject(new Error("not connected")) : Promise.resolve(ok(true)); });
    s.add(2);
    await Promise.resolve();
    await Promise.resolve();
    expect(s.off).toBe(false);
    fail = false;
    s.add(5);
    await Promise.resolve();
    expect(sent).toEqual([2, 5]);
  });
});

describe("leaveFirst", () => {
  it("costs nothing where the wheel didn't scroll back", () => {
    const wrote: number[][] = [];
    expect(leaveFirst("plain", [104], (b) => wrote.push(b), () => { throw new Error("not asked"); })).toBe(false);
    expect(wrote).toEqual([]);
  });

  it("scrolled back: leaves copy mode first, then the keys go, in order, once", async () => {
    markCopyMode("t1", true);
    const wrote: number[][] = [];
    let left: () => void = () => {};
    let asked = 0;
    const leave = () => { asked++; return new Promise<void>((done) => { left = done; }); };
    expect(leaveFirst("t1", [108], (b) => wrote.push(b), leave)).toBe(true);
    expect(leaveFirst("t1", [115], (b) => wrote.push(b), leave)).toBe(true);
    expect(asked).toBe(1);
    expect(wrote).toEqual([]);
    left();
    await Promise.resolve();
    expect(wrote).toEqual([[108], [115]]);
    // Back at the prompt: straight through again.
    expect(leaveFirst("t1", [13], (b) => wrote.push(b), leave)).toBe(false);
  });

  it("sends the keys even when leaving failed, and holds no more than HELD_MAX", async () => {
    markCopyMode("t2", true);
    const wrote: number[][] = [];
    let fail: (e: Error) => void = () => {};
    const leave = () => new Promise<void>((_, no) => { fail = no; });
    expect(leaveFirst("t2", [1], (b) => wrote.push(b), leave)).toBe(true);
    expect(leaveFirst("t2", new Array(HELD_MAX).fill(2), (b) => wrote.push(b), leave)).toBe(false);
    fail(new Error("gone"));
    await Promise.resolve();
    expect(wrote).toEqual([[1]]);
  });
});

describe("the hook", () => {
  it("every terminal's xterm gets the wheel handler", () => {
    const src = Object.values(import.meta.glob<string>("/src/fork/terminal/mount.ts", { query: "?raw", import: "default", eager: true }))[0];
    expect(src).toContain("term.attachCustomWheelEventHandler(keptWheel(terminalId, term));");
    const hooks = Object.values(import.meta.glob<string>("/src/fork/terminal/hooks.ts", { query: "?raw", import: "default", eager: true }))[0];
    expect(hooks).toContain("if (!leaveFirst(terminalId, bytes, send)) send(bytes);");
    const rust = Object.values(import.meta.glob<string>("/src-tauri/src/keep_session.rs", { query: "?raw", import: "default", eager: true }))[0];
    expect(rust).toContain(`static MAX_SCROLL: u32 = ${SCROLL_MAX};`);
  });
});
