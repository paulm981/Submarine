// "Open terminal here" (#72): from a folder in SFTP to a terminal in it.
//
// - A folder in the server pane: a new terminal on that server, which types
//   `cd '<folder>'` once its shell is ready, as on-connect commands wait for
//   the shell (useOnConnect, through withCdHere).
// - A folder in the local pane: a Home terminal that starts there, the
//   folder passed to local_terminal_open, which checks it is one.
//
// A folder's name comes from the server, so what's typed is quoted, and the
// entry isn't offered for a name a shell could read as more than a name:
// a control character (it could press keys), `!` (tcsh expands it even
// inside single quotes), or `\` (fish reads it inside them). Nor for a
// Windows server's folder (`/C:/…`), whose shells take other commands.
import { useEffect, useRef } from "react";
import { TerminalSquare } from "lucide-react";
import { IS_ANDROID, IS_MOBILE } from "../../util/platform";
import { writeTerminal } from "../../util/terminalWrite";

/** A server tab is asked for a terminal in a folder: `{ sessionId, path, root }`. */
export const TERMINAL_HERE = "submarine-terminal-here";
/** Home is asked for a terminal in a folder on this computer: `{ path }`. */
export const HOME_HERE = "submarine-home-terminal-here";

/** The longest folder path offered, in characters. */
const MAX_PATH = 4096;

/** What's typed to go to a server's folder, or null when it isn't offered:
 *  not an absolute path, a Windows one, too long, or with a character a
 *  shell could read as more than a name. */
export const cdLine = (path: string): string | null => {
  if (!path.startsWith("/") || /^\/[A-Za-z]:/.test(path) || path.length > MAX_PATH) return null;
  // eslint-disable-next-line no-control-regex
  if (/[\u0000-\u001f\u007f-\u009f!\\]/.test(path)) return null;
  return `cd '${path.replace(/'/g, `'\\''`)}'`;
};

// Terminals waiting for their shell, and the line to type once it's ready.
// One whose shell never came (it failed to open, or was closed first) is
// let go once MAX_WAITING more are waiting.
const cdOnReady = new Map<string, string>();
const MAX_WAITING = 32;

// Terminal ids opened from SFTP in root mode (#72), so TerminalView starts
// them through `open_root_terminal` (reusing the tab's sudo/dzdo route).
const rootHereIds = new Set<string>();
const pendingHome: string[] = [];
const homeListeners = new Set<(path: string) => void>();

/** A terminal opened from SFTP root mode (`open_root_terminal`, #72). */
export const markRootHere = (terminalId: string) => {
  if (rootHereIds.size >= MAX_WAITING * 2) {
    rootHereIds.delete(rootHereIds.values().next().value!);
  }
  rootHereIds.add(terminalId);
};

/** Whether `terminalId` should open as a root terminal (#72). */
export const isRootHere = (terminalId: string) => rootHereIds.has(terminalId);

/** Drop root-terminal tracking when a terminal closes/unmounts. */
export const forgetRootHere = (terminalId: string) => {
  rootHereIds.delete(terminalId);
};

/** Request a Home terminal in `path`, queuing if HomePane is not mounted yet. */
export const requestHomeHere = (path: string) => {
  if (!path || path.length > MAX_PATH) return;
  if (homeListeners.size === 0) {
    if (pendingHome.length >= MAX_WAITING) pendingHome.shift();
    pendingHome.push(path);
    window.dispatchEvent(new CustomEvent(HOME_HERE, { detail: {} }));
  } else {
    window.dispatchEvent(new CustomEvent(HOME_HERE, { detail: { path } }));
  }
};

/** A terminal opened for a folder: its `cd`, typed once its shell is ready.
 *  Exported for the tests. */
export const waitToCd = (terminalId: string, line: string) => {
  if (cdOnReady.size >= MAX_WAITING) cdOnReady.delete(cdOnReady.keys().next().value!);
  cdOnReady.set(terminalId, line);
};

/** useOnConnect's callback for a terminal, with a waiting `cd` typed once
 *  whatever it types itself has gone (the on-connect commands, after their
 *  check and any question about them): a `cd /app` among them would
 *  otherwise take the terminal elsewhere, and a `sudo -i` would get the
 *  `cd` as its password. Once: a terminal mounting again doesn't type it
 *  twice. */
export const withCdHere = (terminalId: string, ready: (() => void | Promise<void>) | undefined): (() => Promise<void>) | undefined => {
  if (!cdOnReady.has(terminalId)) return ready && (async () => ready());
  return async () => {
    const line = cdOnReady.get(terminalId);
    cdOnReady.delete(terminalId);
    try {
      await ready?.();
    } catch {
      // Typed what it could; the `cd` still goes.
    }
    if (!line) return;
    const data = Array.from(new TextEncoder().encode(`${line}\n`));
    writeTerminal(terminalId, data);
  };
};

// The server tabs that open terminals (TerminalHereListener), by session id,
// with how many of them are mounted. An FTP server's tab shows the same file
// panes but has no terminal (#246), so its folders don't offer one.
const listening = new Map<string, number>();

/** A server tab that can open a terminal for a folder: until the returned
 *  function is called. */
export const listenHere = (sessionId: string): (() => void) => {
  listening.set(sessionId, (listening.get(sessionId) ?? 0) + 1);
  return () => {
    const left = (listening.get(sessionId) ?? 1) - 1;
    if (left > 0) listening.set(sessionId, left);
    else listening.delete(sessionId);
  };
};

/** Whether the tab `sessionId` opens terminals (an SSH server's, not an
 *  FTP server's). */
export const opensTerminals = (sessionId: string) => listening.has(sessionId);

/** The SFTP menu's entry, for one folder: in the server pane (`sessionId`),
 *  or the local one (none), where Home terminals run. Not in an FTP tab's
 *  server pane: there's no terminal there. In SFTP root mode (`root`), opens
 *  as root through sudo/dzdo (#72). */
export const TerminalHereItem = ({ path, sessionId, root = false, done }: { path: string; sessionId?: string; root?: boolean; done: () => void }) => {
  const remote = sessionId !== undefined;
  if (IS_MOBILE || !path || (remote ? cdLine(path) === null || !opensTerminals(sessionId) : IS_ANDROID)) return null;
  const open = () => {
    done();
    if (remote) {
      window.dispatchEvent(new CustomEvent(TERMINAL_HERE, { detail: { sessionId, path, root } }));
    } else {
      requestHomeHere(path);
    }
  };
  return (
    <button onClick={open} className="w-full flex items-center gap-2 p-1.5 rounded hover:bg-white/10 text-left hover:text-white">
      <TerminalSquare size={11} className="text-indigo-400" />
      <span>{root ? "Open root terminal here" : "Open terminal here"}</span>
    </button>
  );
};

/** In a server tab: a terminal for each folder asked for there (TERMINAL_HERE),
 *  opened by `openTerminal` (a new terminal with that id, in front). */
export const TerminalHereListener = ({ sessionId, openTerminal }: { sessionId: string; openTerminal: (id: string) => void }) => {
  const opener = useRef(openTerminal);
  opener.current = openTerminal;
  useEffect(() => {
    const here = (e: Event) => {
      const d = (e as CustomEvent<{ sessionId?: string; path?: string; root?: boolean }>).detail;
      if (d?.sessionId !== sessionId || typeof d.path !== "string") return;
      const line = cdLine(d.path);
      if (!line) return;
      const id = `${sessionId}-term-${Date.now()}`;
      waitToCd(id, line);
      if (d.root) markRootHere(id);
      opener.current(id);
    };
    window.addEventListener(TERMINAL_HERE, here);
    const unlisten = listenHere(sessionId);
    return () => {
      window.removeEventListener(TERMINAL_HERE, here);
      unlisten();
    };
  }, [sessionId]);
  return null;
};

/** Home: a folder asked for (HOME_HERE), for `open` (a new terminal in it). */
export const useHomeHere = (open: (cwd: string) => void) => {
  const opener = useRef(open);
  opener.current = open;
  useEffect(() => {
    const drain = () => {
      while (pendingHome.length > 0) {
        const path = pendingHome.shift();
        if (typeof path === "string" && path.length > 0 && path.length <= MAX_PATH) opener.current(path);
      }
    };
    const here = (e: Event) => {
      drain();
      const path = (e as CustomEvent<{ path?: string }>).detail?.path;
      if (typeof path === "string" && path.length > 0 && path.length <= MAX_PATH) opener.current(path);
    };
    const listener = (p: string) => opener.current(p);
    homeListeners.add(listener);
    drain();
    window.addEventListener(HOME_HERE, here);
    return () => {
      homeListeners.delete(listener);
      window.removeEventListener(HOME_HERE, here);
    };
  }, []);
};
