// Share a set of servers with an AI tab in one step (#356).
//
// From the session tree, a folder or the servers picked are shared with an
// AI tab at once: the ones not open yet open, and each is shared as soon as
// its tab connects. Sharing lets the AI *ask*: each command still waits for
// your Allow unless that server is set to run commands without asking, and
// sharing many at once changes no server's level.
//
// - `shareWhenConnected` notes which server tabs go to which AI tab.
// - `useShareWhenConnected` (in useSessionTree) shares each one once its tab
//   is connected, in one ai_share_many call per AI tab, and forgets one whose
//   tab closed, or that waited longer than WAIT_MS (a server that never
//   connects isn't shared later by surprise).
import { useEffect, useRef, useSyncExternalStore } from "react";
import { invoke } from "@tauri-apps/api/core";
import { SHARE_ALL_MAX } from "../../util/ai";

/** A server tab waiting to be shared: with which AI tab, under what name,
 *  and since when. */
export type ShareWaiting = { sessionId: string; tabId: string; name: string; since: number };

/** How long a tab waits to connect before it's no longer shared when it does. */
export const WAIT_MS = 5 * 60_000;

let waiting: ShareWaiting[] = [];
const listeners = new Set<() => void>();
const changed = () => { for (const l of listeners) l(); };

/** The servers a share can take: SSH ones (RDP, VNC, telnet and serial have
 *  no shell the AI can run commands in), at most SHARE_ALL_MAX. */
export const shareableServers = <S extends { protocol?: string | null }>(list: S[]): S[] =>
  list.filter((s) => (s.protocol ?? "ssh") === "ssh").slice(0, SHARE_ALL_MAX);

/** Note `items` to share with `tabId` once each is connected. A tab already
 *  waiting goes to the newest AI tab asked; none waits past SHARE_ALL_MAX. */
export const shareWhenConnected = (tabId: string, items: { sessionId: string; name: string }[], now = Date.now()) => {
  const fresh = items.map((i) => ({ ...i, tabId, since: now }));
  const ids = new Set(fresh.map((i) => i.sessionId));
  waiting = [...waiting.filter((w) => !ids.has(w.sessionId)), ...fresh].slice(-SHARE_ALL_MAX);
  changed();
};

/** Forget any waiting for these tabs (they were unshared meanwhile). */
export const stopWaiting = (sessionIds: string[]) => {
  const ids = new Set(sessionIds);
  const before = waiting.length;
  waiting = waiting.filter((w) => !ids.has(w.sessionId));
  if (waiting.length !== before) changed();
};

/** What's ready to share now, per AI tab, and what's still waiting: a tab
 *  that's connected goes; one whose tab is gone, or that waited too long,
 *  is dropped. Exported for the tests. */
export const dueShares = (
  list: ShareWaiting[],
  statuses: Record<string, string>,
  open: ReadonlySet<string>,
  now: number,
): { due: Map<string, ShareWaiting[]>; still: ShareWaiting[] } => {
  const due = new Map<string, ShareWaiting[]>();
  const still: ShareWaiting[] = [];
  for (const w of list) {
    if (!open.has(w.sessionId) || now - w.since > WAIT_MS) continue;
    if (statuses[w.sessionId] === "connected") due.set(w.tabId, [...(due.get(w.tabId) ?? []), w]);
    else still.push(w);
  }
  return { due, still };
};

const subscribe = (l: () => void) => {
  listeners.add(l);
  return () => { listeners.delete(l); };
};

/** The tabs waiting to be shared. */
export const useShareWaiting = (): ShareWaiting[] => useSyncExternalStore(subscribe, () => waiting);

/** Shares each waiting tab once it's connected (useSessionTree's). */
export const useShareWhenConnected = (statuses: Record<string, string>, sessions: { id: string }[], onError: (e: unknown) => void) => {
  const list = useShareWaiting();
  const onErrorRef = useRef(onError);
  onErrorRef.current = onError;
  useEffect(() => {
    if (!list.length) return;
    const { due, still } = dueShares(list, statuses, new Set(sessions.map((s) => s.id)), Date.now());
    if (!due.size && still.length === list.length) return;
    waiting = still;
    changed();
    for (const [tabId, ws] of due) {
      invoke("ai_share_many", { tabId, tabs: ws.map((w) => ({ sessionId: w.sessionId, name: w.name })) }).catch((e) => onErrorRef.current(e));
    }
  }, [list, statuses, sessions]);
  // One that waits on a server that never connects is dropped at WAIT_MS,
  // even when nothing else changes.
  useEffect(() => {
    if (!list.length) return;
    const t = window.setTimeout(() => {
      const { still } = dueShares(waiting, {}, new Set(waiting.map((w) => w.sessionId)), Date.now());
      if (still.length !== waiting.length) {
        waiting = still;
        changed();
      }
    }, WAIT_MS + 1000);
    return () => window.clearTimeout(t);
  }, [list]);
};

/** For the tests: start over. */
export const resetShareWaiting = () => { waiting = []; changed(); };
export const shareWaitingNow = () => waiting;
