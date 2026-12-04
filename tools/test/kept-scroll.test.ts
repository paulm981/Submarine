// The wheel in a terminal kept between connections (#334): it scrolls
// tmux's history on the server, one call at a time, and gives the wheel
// back to the terminal where it can't.

import { describe, expect, it } from "vitest";
import { SCROLL_MAX, markInTmux, tmuxScroller, wheelLines, wheelsTmux } from "../../src/fork/terminal/keptScroll";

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
  it("sends one call at a time, adding up what comes meanwhile, kept to SCROLL_MAX", async () => {
    const sent: number[] = [];
    const answers: (() => void)[] = [];
    const s = tmuxScroller((n) => { sent.push(n); return new Promise<void>((done) => answers.push(done)); });
    s.add(3);
    s.add(2);
    s.add(4);
    expect(sent).toEqual([3]);
    answers.shift()!();
    await Promise.resolve();
    await Promise.resolve();
    expect(sent).toEqual([3, 6]);
    s.add(SCROLL_MAX * 3);
    answers.shift()!();
    await Promise.resolve();
    await Promise.resolve();
    expect(sent).toEqual([3, 6, SCROLL_MAX]);
  });

  it("gives the wheel back after a call fails", async () => {
    const sent: number[] = [];
    const s = tmuxScroller((n) => { sent.push(n); return Promise.reject(new Error("old tmux")); });
    s.add(1);
    await Promise.resolve();
    await Promise.resolve();
    expect(s.off).toBe(true);
    s.add(5);
    expect(sent).toEqual([1]);
  });
});

describe("the hook", () => {
  it("every terminal's xterm gets the wheel handler", () => {
    const src = Object.values(import.meta.glob<string>("/src/fork/terminal/mount.ts", { query: "?raw", import: "default", eager: true }))[0];
    expect(src).toContain("term.attachCustomWheelEventHandler(keptWheel(terminalId, term));");
    const rust = Object.values(import.meta.glob<string>("/src-tauri/src/keep_session.rs", { query: "?raw", import: "default", eager: true }))[0];
    expect(rust).toContain(`static MAX_SCROLL: u32 = ${SCROLL_MAX};`);
  });
});
