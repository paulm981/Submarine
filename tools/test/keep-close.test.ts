// Closing a tab ends its kept sessions first (#336), never holding the close up.

import { describe, expect, it, vi } from "vitest";
import { END_ON_CLOSE_MS, endKeptSessions } from "../../src/util/keepSession";

describe("endKeptSessions", () => {
  it("asks once for every closing tab, and waits for the answer", async () => {
    const asked: string[][] = [];
    let answered = false;
    await endKeptSessions(["a", "b"], async (ids) => { asked.push(ids); await Promise.resolve(); answered = true; });
    expect(asked).toEqual([["a", "b"]]);
    expect(answered).toBe(true);
  });

  it("asks nothing for no connected tabs, and a failure doesn't stop the close", async () => {
    const end = vi.fn(() => Promise.reject(new Error("gone")));
    await endKeptSessions([], end);
    expect(end).not.toHaveBeenCalled();
    await expect(endKeptSessions(["a"], end)).resolves.toBeUndefined();
  });

  it("gives up after END_ON_CLOSE_MS on a server that doesn't answer", async () => {
    vi.useFakeTimers();
    let done = false;
    const p = endKeptSessions(["a"], () => new Promise(() => {})).then(() => { done = true; });
    await vi.advanceTimersByTimeAsync(END_ON_CLOSE_MS - 1);
    expect(done).toBe(false);
    await vi.advanceTimersByTimeAsync(1);
    await p;
    expect(done).toBe(true);
    vi.useRealTimers();
  });

  it("is what every tab close does before the tabs go", () => {
    const src = Object.values(import.meta.glob<string>("/src/fork/desktop/hooks.ts", { query: "?raw", import: "default", eager: true }))[0];
    const closing = src.indexOf('await endKeptSessions(ids.filter(id => o.statuses[id] === "connected")');
    expect(closing).toBeGreaterThan(0);
    expect(closing).toBeLessThan(src.indexOf("o.setSessions(prev => prev.filter(s => !closing.has(s.id)));"));
  });
});
