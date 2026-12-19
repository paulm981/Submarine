// Share a set of servers with an AI tab in one step (#356).

import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn(async () => 0) }));

const { dueShares, resetShareWaiting, shareableServers, shareWaitingNow, shareWhenConnected, stopWaiting, WAIT_MS } =
  await import("../../src/fork/desktop/shareSet");
const { SHARE_ALL_MAX, sharedOf } = await import("../../src/util/ai");

beforeEach(() => resetShareWaiting());

describe("which servers a share takes", () => {
  it("SSH servers only, a missing protocol being SSH", () => {
    const list = [{ id: 1, protocol: "ssh" }, { id: 2, protocol: "rdp" }, { id: 3 }, { id: 4, protocol: "telnet" }, { id: 5, protocol: "vnc" }, { id: 6, protocol: null }];
    expect(shareableServers(list).map((s) => s.id)).toEqual([1, 3, 6]);
  });

  it("no more than the backend takes at once", () => {
    const many = Array.from({ length: SHARE_ALL_MAX + 5 }, (_, i) => ({ id: i, protocol: "ssh" }));
    expect(shareableServers(many)).toHaveLength(SHARE_ALL_MAX);
  });
});

describe("sharing each once it's connected", () => {
  const open = (...ids: string[]) => new Set(ids);

  it("shares the connected ones now, by AI tab, and keeps the rest waiting", () => {
    shareWhenConnected("claude", [{ sessionId: "s1", name: "web1" }, { sessionId: "s2", name: "web2" }], 0);
    shareWhenConnected("codex", [{ sessionId: "s3", name: "db1" }], 0);
    const { due, still } = dueShares(shareWaitingNow(), { s1: "connected", s2: "connecting", s3: "connected" }, open("s1", "s2", "s3"), 1000);
    expect(due.get("claude")?.map((w) => w.name)).toEqual(["web1"]);
    expect(due.get("codex")?.map((w) => w.name)).toEqual(["db1"]);
    expect(still.map((w) => w.sessionId)).toEqual(["s2"]);
  });

  it("drops one whose tab closed, and one that waited too long to connect", () => {
    shareWhenConnected("claude", [{ sessionId: "s1", name: "web1" }, { sessionId: "s2", name: "web2" }], 0);
    const closed = dueShares(shareWaitingNow(), { s1: "connecting" }, open("s1"), 1000);
    expect(closed.still.map((w) => w.sessionId)).toEqual(["s1"]);
    // A server that connects after the wait isn't shared by surprise.
    const late = dueShares(shareWaitingNow(), { s1: "connected", s2: "connected" }, open("s1", "s2"), WAIT_MS + 1);
    expect(late.due.size).toBe(0);
    expect(late.still).toEqual([]);
  });

  it("a tab asked again goes to the AI tab asked last, once", () => {
    shareWhenConnected("claude", [{ sessionId: "s1", name: "web1" }], 0);
    shareWhenConnected("codex", [{ sessionId: "s1", name: "web1" }], 0);
    expect(shareWaitingNow().map((w) => [w.sessionId, w.tabId])).toEqual([["s1", "codex"]]);
  });

  it("forgets a waiting one that was unshared meanwhile", () => {
    shareWhenConnected("claude", [{ sessionId: "s1", name: "web1" }, { sessionId: "s2", name: "web2" }], 0);
    stopWaiting(["s1"]);
    expect(shareWaitingNow().map((w) => w.sessionId)).toEqual(["s2"]);
  });

  it("never holds more than the backend takes at once", () => {
    const many = Array.from({ length: SHARE_ALL_MAX + 10 }, (_, i) => ({ sessionId: `s${i}`, name: `n${i}` }));
    shareWhenConnected("claude", many, 0);
    expect(shareWaitingNow()).toHaveLength(SHARE_ALL_MAX);
  });
});

describe("the AI pane's ticks", () => {
  it("ticks the open servers shared with that AI tab", () => {
    const open = [{ id: "s1", name: "web1" }, { id: "s2", name: "web2" }, { id: "s3", name: "db1" }];
    const tab = { servers: [{ session_id: "s3" }, { session_id: "s9" }] } as never;
    expect(sharedOf(open, tab).map((s) => s.id)).toEqual(["s3"]);
  });
});
