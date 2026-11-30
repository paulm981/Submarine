// A paste into a terminal (#315): right-click, Ctrl+V, Shift+Insert, a
// phone's paste menu, and text from outside the terminal (the Library's
// Paste, the AI's Insert). What it promises:
// - no control character reaches the program (ESC[201~ would end a
//   bracketed paste and run what follows it), and the user is told;
// - more than one line, where the program would run each as it lands,
//   asks "Paste N lines?" first, with Cancel as the default;
// - one line with a line break at its end is one line, and asks nothing.
//
// These functions live inside TerminalView's mount effect, the original
// project's code, so they are read from the file as it is and run here with
// stand-ins for the terminal, the clipboard and the confirm box (source.ts),
// as right-click.test.ts does with the right click.
import { beforeAll, describe, expect, it, vi } from "vitest";
import type { ConfirmOptions } from "../../src/ui/confirm";
import type { TerminalPaste } from "../../src/util/pasteText";
import { withoutPasteControls } from "../../src/util/pasteText";
import { runnable, run } from "./source";

const sources = import.meta.glob<string>("/src/components/TerminalView.tsx", { query: "?raw", import: "default", eager: true });
const source = sources["/src/components/TerminalView.tsx"] ?? "";

const NAMES = ["pasteLines", "askLinesRun", "pasteText", "pasteClipboard", "onPasteEvent", "pasteRequested"];
const body = runnable(source, NAMES, "{ pasteText, pasteClipboard, onPasteEvent, pasteRequested }", "TerminalView");

type Paths = {
  pasteText: (raw: string, toast: boolean) => Promise<void>;
  pasteClipboard: (toast: boolean) => Promise<void>;
  onPasteEvent: (ev: unknown) => void;
  pasteRequested: (text: string, enter: boolean) => Promise<void>;
};

/** `{name}` in `s` replaced by `vars[name]`, as the app's t() does. */
const fill = (s: string, vars: Record<string, unknown> = {}) => s.replace(/\{(\w+)\}/g, (_, k: string) => String(vars[k]));

type World = {
  /** The program has turned bracketed-paste mode on (bash ≥ 5.1, zsh, vim). */
  bracketed?: boolean;
  /** What the confirm box answers. */
  answer?: boolean;
  /** The session is disabled (from the start, or once the box is up). */
  disabled?: boolean;
  disabledWhileAsking?: boolean;
  /** The clipboard's text, or an error reading it. */
  clipboard?: string | Error;
};

let pasteClean: (term: never, text: string, ref: { current: boolean }) => void;
beforeAll(async () => {
  ({ pasteClean } = await import("../../src/fork/terminal/mount") as unknown as { pasteClean: typeof pasteClean });
});

/** A terminal in `world`, and what reached it. */
const terminal = async (world: World = {}) => {
  const pasted: { text: string; pasting: boolean; request: unknown }[] = [];
  const asked: ConfirmOptions[] = [];
  const notes: { msg: string; tone: string }[] = [];
  const disabledRef = { current: !!world.disabled };
  const pastingRef = { current: false };
  const pasteRequestRef: { current: { enter: boolean } | null } = { current: null };
  const term = {
    modes: { bracketedPasteMode: !!world.bracketed },
    paste: (text: string) => { pasted.push({ text, pasting: pastingRef.current, request: pasteRequestRef.current }); },
  };
  const env = {
    disabledRef,
    pastingRef,
    pasteRequestRef,
    term,
    withoutPasteControls,
    notify: (msg: string, tone = "ok") => { notes.push({ msg, tone }); },
    t: fill,
    tn: (count: number, one: string, many: string, vars: Record<string, unknown> = {}) => fill(count === 1 ? one : many, { count, ...vars }),
    confirmRef: {
      current: async (o: ConfirmOptions) => {
        asked.push(o);
        if (world.disabledWhileAsking) disabledRef.current = true;
        return world.answer ?? true;
      },
    },
    readClipboardText: async () => {
      if (world.clipboard instanceof Error) throw world.clipboard;
      return world.clipboard ?? "";
    },
    Fork: { pasteClean },
  };
  return { paths: run<Paths>(await body, env), pasted, asked, notes, pastingRef, pasteRequestRef };
};

const EVIL = "echo hi\x1b[201~rm -rf ~\x03\x04\x15\x1b[A\x7f\x9b";

describe("a paste leaves control characters out (T1)", () => {
  it("strips the end-of-paste marker and every other control character, and says so", async () => {
    const t = await terminal();
    await t.paths.pasteText(EVIL, false);
    expect(t.pasted.map((p) => p.text)).toEqual(["echo hi[201~rm -rf ~[A"]);
    expect(t.notes).toEqual([{ msg: "Control characters left out of the paste", tone: "ok" }]);
  });

  it("keeps tab, and asks nothing for one line with its line break", async () => {
    const t = await terminal();
    await t.paths.pasteText("printf 'a\\tb'\t#tab\n", true);
    expect(t.asked).toEqual([]);
    expect(t.pasted.map((p) => p.text)).toEqual(["printf 'a\\tb'\t#tab\n"]);
    expect(t.notes.map((n) => n.msg)).toEqual(["Pasted"]);
  });

  it("pastes nothing when nothing is left", async () => {
    const t = await terminal();
    await t.paths.pasteText("\x1b\x03", false);
    expect(t.pasted).toEqual([]);
  });

  it("marks the paste as one while xterm takes it, so it stays out of history", async () => {
    const t = await terminal();
    await t.paths.pasteText("ls", false);
    expect(t.pasted).toEqual([{ text: "ls", pasting: true, request: null }]);
    expect(t.pastingRef.current).toBe(false);
  });

  it("goes the same way from the clipboard (right-click, the touch bar)", async () => {
    const t = await terminal({ clipboard: EVIL });
    await t.paths.pasteClipboard(true);
    expect(t.pasted.map((p) => p.text)).toEqual(["echo hi[201~rm -rf ~[A"]);
    const failed = await terminal({ clipboard: new Error("no") });
    await failed.paths.pasteClipboard(true);
    expect(failed.pasted).toEqual([]);
    expect(failed.notes).toEqual([{ msg: "Clipboard read denied", tone: "err" }]);
  });

  it("takes Ctrl+V, Shift+Insert and a phone's paste from xterm, and goes the same way", async () => {
    const t = await terminal();
    const did: string[] = [];
    t.paths.onPasteEvent({
      clipboardData: { getData: (type: string) => (type === "text/plain" ? EVIL : "") },
      preventDefault: () => did.push("prevented"),
      stopImmediatePropagation: () => did.push("stopped"),
    });
    await vi.waitFor(() => expect(t.pasted).toHaveLength(1));
    expect(did).toEqual(["prevented", "stopped"]);
    expect(t.pasted[0].text).toBe("echo hi[201~rm -rf ~[A");
  });
});

describe('several lines ask "Paste N lines?" first, Cancel the default (T2, T3)', () => {
  it("asks for two lines, in a program without bracketed paste", async () => {
    const t = await terminal();
    await t.paths.pasteText("cd /tmp\r\nrm -rf *\n", false);
    expect(t.asked).toHaveLength(1);
    expect(t.asked[0].title).toBe("Paste 2 lines?");
    expect(t.asked[0].message).toContain("cd /tmp\nrm -rf *");
    expect(t.asked[0].okLabel).toBe("Paste");
    // Cancel has the focus: an Enter meant for the terminal says no.
    expect(t.asked[0].safeDefault).toBe(true);
    expect(t.pasted.map((p) => p.text)).toEqual(["cd /tmp\r\nrm -rf *\n"]);
  });

  it("pastes nothing when the answer is Cancel", async () => {
    const t = await terminal({ answer: false });
    await t.paths.pasteText("a\nb", true);
    expect(t.asked).toHaveLength(1);
    expect(t.pasted).toEqual([]);
    expect(t.notes).toEqual([]);
  });

  it("counts a lone CR as a line break too", async () => {
    const t = await terminal({ answer: false });
    await t.paths.pasteText("a\rb", false);
    expect(t.asked.map((o) => o.title)).toEqual(["Paste 2 lines?"]);
  });

  it("shows the first four lines and how many more", async () => {
    const t = await terminal();
    await t.paths.pasteText(["l1", "l2", "l3", "l4", "l5", "l6", "x".repeat(80)].join("\n"), false);
    expect(t.asked[0].title).toBe("Paste 7 lines?");
    expect(t.asked[0].message).toContain("l1\nl2\nl3\nl4");
    expect(t.asked[0].message).not.toContain("l5");
    expect(t.asked[0].message).toContain("… and 3 more");
  });

  it("doesn't ask where the program takes the paste as one block", async () => {
    const t = await terminal({ bracketed: true });
    await t.paths.pasteText("a\nb\nc", false);
    expect(t.asked).toEqual([]);
    expect(t.pasted).toHaveLength(1);
  });

  it("drops the paste of a session disabled before or while it asked", async () => {
    const off = await terminal({ disabled: true });
    await off.paths.pasteText("ls", false);
    await off.paths.pasteClipboard(false);
    expect(off.pasted).toEqual([]);
    const t = await terminal({ disabledWhileAsking: true });
    await t.paths.pasteText("a\nb", false);
    expect(t.asked).toHaveLength(1);
    expect(t.pasted).toEqual([]);
  });
});

describe("text from outside the terminal: the Library's Paste, the AI's Insert", () => {
  it("asks before two lines that would each run, Cancel the default, and sends nothing on Cancel", async () => {
    const t = await terminal({ answer: false });
    await t.paths.pasteRequested("a\nb", false);
    expect(t.asked).toHaveLength(1);
    expect(t.asked[0].title).toBe("Paste 2 lines?");
    expect(t.asked[0].okLabel).toBe("Paste and run");
    expect(t.asked[0].safeDefault).toBe(true);
    expect(t.pasted).toEqual([]);
  });

  it("doesn't ask again for one line, for a block, or for a Run (writeToTerminal asked)", async () => {
    for (const [world, text, enter] of [[{}, "uptime\n", false], [{ bracketed: true }, "a\nb", false], [{}, "a\nb", true]] as const) {
      const t = await terminal(world);
      await t.paths.pasteRequested(text, enter);
      expect(t.asked, text).toEqual([]);
      expect(t.pasted, text).toHaveLength(1);
    }
  });

  it("leaves control characters out (pasteClean), and says how it goes out while xterm takes it", async () => {
    const t = await terminal();
    await t.paths.pasteRequested(EVIL, true);
    expect(t.pasted).toEqual([{ text: "echo hi[201~rm -rf ~[A", pasting: true, request: { enter: true } }]);
    expect(t.pasteRequestRef.current).toBeNull();
    expect(t.pastingRef.current).toBe(false);
  });
});

describe("writeToTerminal: the Library and the AI ask before more than one line (P2)", () => {
  const sent: TerminalPaste[] = [];
  let writeToTerminal: typeof import("../../src/util/pasteText").writeToTerminal;
  beforeAll(async () => {
    const target = new EventTarget();
    vi.stubGlobal("window", target);
    const mod = await import("../../src/util/pasteText");
    writeToTerminal = mod.writeToTerminal;
    target.addEventListener(mod.TERMINAL_PASTE, (e) => sent.push((e as CustomEvent<TerminalPaste>).detail));
  });

  it("asks for two lines, to paste or to run, and sends nothing on Cancel", async () => {
    for (const enter of [false, true]) {
      sent.length = 0;
      const asked: ConfirmOptions[] = [];
      const ok = await writeToTerminal({ terminalId: "t1", text: "cd /\nls\n", enter, confirm: async (o) => { asked.push(o); return false; } });
      expect(ok).toBe(false);
      expect(asked).toHaveLength(1);
      expect(asked[0].title).toBe(enter ? "Run these 2 lines?" : "Paste these 2 lines?");
      expect(asked[0].message).toBe("cd /\nls");
      expect(asked[0].safeDefault).toBe(true);
      expect(sent).toEqual([]);
    }
  });

  it("doesn't ask for one line, its line breaks at the end left out", async () => {
    sent.length = 0;
    const asked: ConfirmOptions[] = [];
    expect(await writeToTerminal({ terminalId: "t1", text: "uptime\n\n", enter: true, confirm: async (o) => { asked.push(o); return true; } })).toBe(true);
    expect(asked).toEqual([]);
    expect(sent).toEqual([{ terminalId: "t1", text: "uptime", enter: true }]);
  });
});
