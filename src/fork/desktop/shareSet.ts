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
// - `setAutoShare` (#383): one AI tab at a time can also take every SSH tab
//   opened after that, once it connects. Off until turned on, never saved,
//   and it ends when that AI tab closes or is stopped. It lives here, in the
//   page: no MCP tool reaches it, so the AI can't turn it on.
import { useEffect, useRef, useSyncExternalStore } from "react";
import { invoke } from "@tauri-apps/api/core";
import { SHARE_ALL_MAX, useAi } from "../../util/ai";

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
export const useShareWhenConnected = (statuses: Record<string, string>, sessions: { id: string; serverName?: string; protocol?: string | null }[], onError: (e: unknown) => void) => {
  const list = useShareWaiting();
  const onErrorRef = useRef(onError);
  onErrorRef.current = onError;
  useAutoShare(statuses, sessions, (e) => onErrorRef.current(e));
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

/** Sharing the tabs opened from now on (#383): with which AI tab, which tabs
 *  were open already (`before`, null until the next look at the tabs fills
 *  it), and which were shared this way (each once: one unshared by hand
 *  stays so). */
export type AutoShare = { tabId: string; before: ReadonlySet<string> | null; done: ReadonlySet<string> };

let auto: AutoShare | null = null;

/** Share the tabs opened from now on with `tabId`, or stop (null). One AI
 *  tab at a time: turning it on for one turns it off for the others. */
export const setAutoShare = (tabId: string | null) => {
  if ((auto?.tabId ?? null) === tabId) return;
  auto = tabId ? { tabId, before: null, done: new Set() } : null;
  changed();
};

/** The AI tab that takes the tabs opened from now on, if any. */
export const useAutoShareTab = (): string | null => useSyncExternalStore(subscribe, () => auto?.tabId ?? null);

/** What `auto` shares now: SSH tabs that weren't open when it was turned on,
 *  connected, and not shared this way yet, at most SHARE_ALL_MAX. Exported
 *  for the tests. */
export const autoSharesDue = (
  a: AutoShare,
  sessions: { id: string; serverName?: string; protocol?: string | null }[],
  statuses: Record<string, string>,
): { sessionId: string; name: string }[] =>
  a.before === null ? [] : sessions
    .filter((s) => (s.protocol ?? "ssh") === "ssh" && !a.before!.has(s.id) && !a.done.has(s.id) && statuses[s.id] === "connected")
    .slice(0, SHARE_ALL_MAX)
    .map((s) => ({ sessionId: s.id, name: s.serverName ?? s.id }));

/** `a` without the tabs that have closed since: a server's tab opened again
 *  has the same id (session-<server>), and counts as opened from now on.
 *  The same object when nothing closed. Exported for the tests. */
export const withoutClosed = (a: AutoShare, open: ReadonlySet<string>): AutoShare => {
  const gone = (ids: ReadonlySet<string> | null) => !!ids && [...ids].some((id) => !open.has(id));
  if (!gone(a.before) && !gone(a.done)) return a;
  return {
    ...a,
    before: a.before && new Set([...a.before].filter((id) => open.has(id))),
    done: new Set([...a.done].filter((id) => open.has(id))),
  };
};

/** Shares the tabs opened from now on (useShareWhenConnected's), and turns it
 *  off once its AI tab is gone. */
const useAutoShare = (statuses: Record<string, string>, sessions: { id: string; serverName?: string; protocol?: string | null }[], onError: (e: unknown) => void) => {
  const tabId = useAutoShareTab();
  const tabs = useAi().tabs;
  useEffect(() => {
    if (!auto) return;
    if (!tabs.some((t) => t.id === auto!.tabId)) {
      setAutoShare(null);
      return;
    }
    if (auto.before === null) {
      // The tabs open when it was turned on aren't "opened from now on".
      auto = { ...auto, before: new Set(sessions.map((s) => s.id)) };
      return;
    }
    auto = withoutClosed(auto, new Set(sessions.map((s) => s.id)));
    const due = autoSharesDue(auto, sessions, statuses);
    if (!due.length) return;
    auto = { ...auto, done: new Set([...auto.done, ...due.map((d) => d.sessionId)]) };
    invoke("ai_share_many", { tabId: auto.tabId, tabs: due }).catch(onError);
  }, [tabId, tabs, statuses, sessions]);
};

/** The connected SSH tabs, for Share with AI's menu in a server tab (#383):
 *  DesktopAiPanel keeps it, from the same list the AI panel's ticks use. */
let openShareable: { id: string; name: string }[] = [];
export const setOpenShareable = (list: { id: string; name: string }[]) => {
  if (list.length === openShareable.length && list.every((s, i) => s.id === openShareable[i].id && s.name === openShareable[i].name)) return;
  openShareable = list;
  changed();
};
export const useOpenShareable = () => useSyncExternalStore(subscribe, () => openShareable);

/** For the tests: start over. */
export const resetShareWaiting = () => { waiting = []; auto = null; changed(); };
export const autoShareNow = () => auto;
export const shareWaitingNow = () => waiting;
