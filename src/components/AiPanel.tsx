import { ReactNode, useEffect, useLayoutEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { Bot, Check, ChevronDown, ChevronRight, ChevronUp, Clock, Loader2, ShieldAlert, Square, X, Zap } from "lucide-react";
import { AiConnectAsk, AiDone, AiPending, AiRunning, AiServerAsk, AiServerCandidate, AiSnapshot, cardsOf, openServerTab, pickFrom, serverTarget, copyCard, followLimit, followSoFar, passwordAsk, runnerWarning, sharedOf, suggestPattern, STEERED_BY_OUTPUT, nonRootGrant } from "../util/ai";
import { ServerPicks } from "./AiServerPicks";
import { setAutoShare, useAutoShareTab } from "../fork/desktop/shareSet";
import { formatBytes } from "../fork/bulk/plan";
import { HIDDEN_CONTROLS } from "../util/fileName";
import { WILDCARD_WARNING } from "./AiTrust";

// The AI panel (#32): one for the whole app, docked on the right and opened
// from the title bar's AI button. It holds what every AI tab does, on every
// server: who has what shared (and Stop), the requests waiting for you, what
// is running, and what ran — the exit code, all of the output, and what the
// AI was given.
//
// A request never takes the keyboard: nothing here takes focus, the buttons
// can't be reached with Tab, and only a click (never Enter or Space) allows
// or denies, so typing in a terminal can't approve anything. The fields a
// card can show (a note with Deny, the rule for "Always allow", the root
// password for a request as root) take the keyboard only when clicked, and
// Enter in them does nothing: they never approve anything by themselves.

/// A click with the mouse (or a tap), not a key: a keyboard "click" has no
/// detail count.
const byPointer = (e: React.MouseEvent) => e.detail > 0;

// What would hide or reorder text, shown plainly: the characters file names
// are checked for (HIDDEN_CONTROLS), and the other control characters but
// tab and newline. Matched by code point (the `u` flag), so a character
// outside the BMP shows as one code.
const OTHER_CONTROLS = /[\u0000-\u0008\u000B-\u001F\u007F-\u009F]/gu;
const HIDDEN_SOURCE = `${HIDDEN_CONTROLS.source}|${OTHER_CONTROLS.source}`;

/// `text` with every hidden or control character shown as its code, marked.
export const showPlainly = (text: string): ReactNode[] => {
  const re = new RegExp(HIDDEN_SOURCE, "gu");
  const out: ReactNode[] = [];
  let last = 0;
  for (const m of text.matchAll(re)) {
    const at = m.index ?? 0;
    if (at > last) out.push(text.slice(last, at));
    const code = m[0].codePointAt(0)!.toString(16).toUpperCase().padStart(4, "0");
    out.push(
      <span key={at} className="px-0.5 mx-px rounded bg-amber-500/20 text-amber-300 font-bold" title="A hidden or control character">
        ⟨U+{code}⟩
      </span>,
    );
    last = at + m[0].length;
  }
  if (last < text.length) out.push(text.slice(last));
  return out;
};

const hasHidden = (text: string) => new RegExp(HIDDEN_SOURCE, "u").test(text);

const time = (iso: string) => {
  const d = new Date(iso);
  return isNaN(d.getTime()) ? "" : d.toLocaleTimeString();
};

const NoFocusButton = ({ onPick, className, children, title, onDown, accept }: {
  onPick: () => void; className: string; children: ReactNode; title?: string;
  /// Told of the mouse going down on it.
  onDown?: () => void;
  /// Whether this click counts, beyond being a pointer's.
  accept?: (e: React.MouseEvent) => boolean;
}) => (
  <button
    type="button"
    tabIndex={-1}
    title={title}
    onMouseDown={(e) => { e.preventDefault(); onDown?.(); }}
    onClick={(e) => { if (byPointer(e) && (!accept || accept(e))) onPick(); }}
    onKeyDown={(e) => e.preventDefault()}
    className={className}
  >
    {children}
  </button>
);

/// How long a request's card ignores clicks after it appears or moves.
const SETTLE_MS = 500;

/// A card's clicks that count (SETTLE_MS): `down` as the button goes down,
/// `accept` as the click comes. Only a single click, pressed and released
/// on the card, and not within SETTLE_MS of it appearing or moving on the
/// screen, by a render, scrolling, a resize or text above it wrapping.
const useSettledClicks = (ref: React.RefObject<HTMLDivElement>) => {
  const settledAt = useRef(0);
  const lastTop = useRef<number | null>(null);
  const downHere = useRef(false);
  // Where it is on screen now, against where it was: moved, its clicks wait
  // SETTLE_MS again. On the screen, not in its list (offsetTop), so
  // scrolling counts too: the AI withdrawing a card above can make the
  // panel scroll this one under the pointer without it moving in the list.
  const moved = () => {
    const el = ref.current;
    if (!el) return false;
    const top = el.getBoundingClientRect().top;
    if (lastTop.current === top) return false;
    lastTop.current = top;
    settledAt.current = performance.now() + SETTLE_MS;
    downHere.current = false;
    return true;
  };
  // On every render (any change to the panel).
  useLayoutEffect(() => { moved(); });
  // And when it moves without a render: any scrolling (caught on the way
  // down, so the panel's own counts), the window resizing, text above it
  // wrapping differently.
  useEffect(() => {
    const el = ref.current;
    if (!el) return;
    const check = () => { moved(); };
    document.addEventListener("scroll", check, true);
    window.addEventListener("resize", check);
    const ro = typeof ResizeObserver === "undefined" ? null : new ResizeObserver(check);
    if (ro) {
      ro.observe(el);
      if (el.parentElement) ro.observe(el.parentElement);
    }
    return () => {
      document.removeEventListener("scroll", check, true);
      window.removeEventListener("resize", check);
      ro?.disconnect();
    };
  }, []);
  // Looked at again as the button goes down and as the click comes: a move
  // nothing above reported still counts.
  const accept = (e: React.MouseEvent) => {
    const ok = !moved() && e.detail === 1 && downHere.current && performance.now() >= settledAt.current;
    downHere.current = false;
    return ok;
  };
  const down = () => { downHere.current = !moved() && performance.now() >= settledAt.current; };
  return { down, accept };
};

const HEARS_THE_SAME = "The AI hears the same as when you say no to a server you have, so it can't learn which names you have.";

/// An AI app you started yourself connected (#387): Allow makes it an AI
/// tab, like Claude Code's from Home; "until Submarine closes" lets one by
/// the same name in without asking until then; Disconnect ends it. The name
/// is the program's own claim, so the card says "calling itself". Allowing
/// shares nothing. Its buttons take the same deliberate click as a request's.
export const ConnectAskCard = ({ a, act }: { a: AiConnectAsk; act: (cmd: string, args: Record<string, unknown>) => void }) => {
  const ref = useRef<HTMLDivElement>(null);
  const { down, accept } = useSettledClicks(ref);
  const answer = (allow: boolean, remember: boolean) => act("ai_connect_answer", { tabId: a.tab_id, allow, remember });
  const button = "h-8 rounded-lg text-[11px] font-bold uppercase tracking-wider flex items-center justify-center gap-1.5";
  return (
    <div ref={ref} role="group" aria-label={`${a.label} wants to connect`} className="mx-3 my-2 p-3 rounded-xl border border-primary/30 bg-primary/[0.04] space-y-2">
      <p className="text-[12px] text-zinc-200 leading-snug">
        A program calling itself <span className="font-semibold text-white">{showPlainly(a.name)}</span> connected to Submarine. Allow it as an AI tab?
      </p>
      <p className="text-[11px] text-zinc-400 leading-snug">
        Allowing it shares nothing: it can only ask to run commands on servers you share with it, and each waits for your Allow unless that server is set otherwise. It never gets a key, a password or a server's address. Until you answer, it can do nothing.
      </p>
      <div className="flex gap-2">
        <NoFocusButton onPick={() => answer(true, false)} onDown={down} accept={accept}
          className={`${button} flex-1 bg-primary/15 border border-primary/40 text-primary hover:bg-primary hover:text-zinc-950`}>
          <Check size={13} /> Allow
        </NoFocusButton>
        <NoFocusButton onPick={() => answer(false, false)} onDown={down} accept={accept}
          className={`${button} flex-1 border border-white/10 text-zinc-300 hover:border-red-400/50 hover:text-red-300`}>
          <X size={13} /> Disconnect
        </NoFocusButton>
      </div>
      <NoFocusButton onPick={() => answer(true, true)} onDown={down} accept={accept}
        title={`An app connecting as ${a.name} is an AI tab without asking, until Submarine closes, AI tools are turned off or the profile locks.`}
        className={`${button} w-full border border-white/10 text-zinc-300 hover:border-primary/40 hover:text-primary normal-case tracking-normal font-semibold`}>
        Allow {showPlainly(a.name)} until Submarine closes
      </NoFocusButton>
    </div>
  );
};

/// The AI asking for a server by name (#32): Share opens its tab, if it
/// isn't open, and shares it once it's connected; Don't share, or Dismiss
/// where no saved server has the name, tells the AI the same either way.
/// Where several saved servers have the name (#230), it lists them, those
/// open now first, and you share the one you mean: one open now is shared
/// from its tab at once. Nothing is shared without a click.
/// Its buttons take the same deliberate click as a request's.
export const ServerAskCard = ({ a, act }: { a: AiServerAsk; act: (cmd: string, args: Record<string, unknown>) => void }) => {
  const ref = useRef<HTMLDivElement>(null);
  const { down, accept } = useSettledClicks(ref);
  const found = a.server_id !== null && a.server_name !== null;
  const share = () => {
    if (!found || a.connecting) return;
    openServerTab(a.server_id!);
    act("ai_answer_server_ask", { id: a.id, share: true });
  };
  // One of several: Rust takes only one this request found.
  const pick = (c: AiServerCandidate) => {
    if (a.connecting) return;
    // Its tab is up already: shared from it, not opened again.
    if (!c.open) openServerTab(c.id);
    act("ai_answer_server_ask", { id: a.id, share: true, serverId: c.id });
  };
  const choosing = a.many && !found && !a.connecting;
  const list = pickFrom(a);
  const button = "flex-1 h-8 rounded-lg text-[11px] font-bold uppercase tracking-wider flex items-center justify-center gap-1.5";
  const where = (c: AiServerCandidate) => (
    <span className="min-w-0 flex-1 truncate text-[11px]">
      {c.folder && <span className="text-zinc-500">{showPlainly(c.folder)} · </span>}
      <span className="font-mono text-zinc-200">{showPlainly(serverTarget(c))}</span>
    </span>
  );
  return (
    <div ref={ref} className="mx-3 my-2 p-3 rounded-xl border border-primary/30 bg-primary/[0.04] space-y-2">
      <p className="text-[12px] text-zinc-200 leading-snug">
        <span className="font-semibold">{a.tab_label}</span>{" "}
        {found
          ? a.connecting
            ? <>asked for <span className="font-semibold text-white">{showPlainly(a.server_name!)}</span>. Connecting…</>
            : <>asks to use <span className="font-semibold text-white">{showPlainly(a.server_name!)}</span>. Share it?</>
          : <>asked for a server named <span className="font-mono text-white">{showPlainly(a.asked)}</span>.</>}
      </p>
      <p className="text-[11px] text-zinc-400 leading-snug">
        {found
          ? a.connecting
            ? "It's shared once its tab is connected. Don't share, or Stop, before then, and it isn't."
            : "Its tab opens if it isn't open, and once it's connected the AI can ask to run commands there, under its own approval level."
          : a.many
            ? <>More than one saved server is named <span className="font-mono text-zinc-200">{showPlainly(a.asked)}</span>. Share the one you mean:</>
            : "No saved server has that name."}
        {!found && !a.many && ` ${HEARS_THE_SAME}`}
      </p>
      {choosing && (
        <div className="space-y-1.5">
          {list.open.map((c) => (
            <div key={c.id} className="p-2 rounded-lg border border-primary/40 bg-primary/[0.08] space-y-1.5">
              <div className="flex">{where(c)}</div>
              <NoFocusButton onPick={() => pick(c)} onDown={down} accept={accept}
                className={`${button} w-full bg-primary text-zinc-950 hover:bg-primary/85`}>
                <Check size={13} /> Use this one (open now)
              </NoFocusButton>
            </div>
          ))}
          {list.open.length > 0 && list.others.length > 0 && (
            <p className="pt-1 text-[10px] uppercase tracking-wider text-zinc-500">Other saved servers with this name</p>
          )}
          {list.others.map((c) => (
            <div key={c.id} className="flex items-center gap-2">
              {where(c)}
              <NoFocusButton onPick={() => pick(c)} onDown={down} accept={accept}
                className="shrink-0 h-7 px-2.5 rounded-lg text-[10px] font-bold uppercase tracking-wider flex items-center gap-1 bg-primary/15 border border-primary/40 text-primary hover:bg-primary hover:text-zinc-950">
                <Check size={12} /> Share
              </NoFocusButton>
            </div>
          ))}
          {list.unlisted && <p className="text-[11px] text-zinc-400 leading-snug">{list.unlisted}</p>}
        </div>
      )}
      {!found && a.many && <p className="text-[11px] text-zinc-400 leading-snug">{HEARS_THE_SAME}</p>}
      <div className="flex gap-2">
        {found && !a.connecting && (
          <NoFocusButton onPick={share} onDown={down} accept={accept}
            className={`${button} bg-primary/15 border border-primary/40 text-primary hover:bg-primary hover:text-zinc-950`}>
            <Check size={13} /> Share
          </NoFocusButton>
        )}
        <NoFocusButton onPick={() => act("ai_answer_server_ask", { id: a.id, share: false })} onDown={down} accept={accept}
          className={`${button} bg-zinc-900 border border-white/10 text-zinc-300 hover:border-red-400/50 hover:text-red-300`}>
          <X size={13} /> {found || a.many ? "Don't share" : "Dismiss"}
        </NoFocusButton>
      </div>
    </div>
  );
};

/// A request waiting for you. Its Allow and Deny only take a deliberate
/// click: a single click (not a double-click's second), pressed and
/// released on this card, and not within SETTLE_MS of the card appearing or
/// moving. A card that comes back (a request as root asking for the
/// password) is a new card: its key has the time it was asked again. So when a card above it goes (the AI can withdraw one) and this
/// one slides up under the pointer, a click meant for the other can't
/// decide it.
export const PendingCard = ({ p, members, level, decide, act, onGoToServer }: {
  p: AiPending;
  /// A request on several servers (#158): every server's request, `p`
  /// first. Its Allow, Deny and "Allow everything" answer them all.
  members?: AiPending[];
  /// The server's approval level now (#115).
  level: number;
  /// Allow (with the password typed on a card as root, if any), or
  /// Deny with an optional note for the AI.
  decide: (allow: boolean, note?: string, password?: string) => void;
  /// The card's other actions: "Always allow this command here" and "Allow
  /// everything here until this AI tab closes".
  act: (cmd: string, args: Record<string, unknown>) => void;
  onGoToServer: (sessionId: string) => void;
}) => {
  const ref = useRef<HTMLDivElement>(null);
  // Which of the card's extra parts is open: the rule to save, or the note
  // to deny with.
  const [extra, setExtra] = useState<"rule" | "note" | null>(null);
  const [rule, setRule] = useState(p.command.trim());
  const [ruleScope, setRuleScope] = useState<"server" | "folder">("server");
  const [note, setNote] = useState("");
  const suggested = suggestPattern(p.command);
  const hasFolder = p.folder_id != null && !!p.folder_name;
  // The login's password for a request as root (#120, #232): typed here,
  // sent only with Allow, to the app, which hands it to dzdo's or sudo's own
  // prompt.
  // Never shown, and cleared as it's sent or when the card asks again.
  const [password, setPassword] = useState("");
  useEffect(() => { setPassword(""); }, [p.password]);
  const asksPassword = p.as_root && p.password !== "none";
  const allow = () => {
    const typed = asksPassword ? password : "";
    setPassword("");
    decide(true, undefined, typed);
  };
  // The AI's own `*` (a glob in its command) would allow far more as a
  // rule: it has to be edited first.
  const globAsRule = rule.trim().endsWith("*") && rule.trim() === p.command.trim();
  // A wildcard rule for a command that runs other commands takes one more
  // click, for the rule as it is when that click comes.
  const runner = runnerWarning(rule);
  const [confirmed, setConfirmed] = useState<string | null>(null);
  // When it was asked for: the confirming click waits SETTLE_MS after it.
  const confirmedAt = useRef(0);
  const { down, accept } = useSettledClicks(ref);
  const loginIsRoot = p.user === "root";
  const many = members && members.length > 1 ? members : null;
  const grant = nonRootGrant(p, many);
  // "Try one first" on a command for several servers: its first server
  // alone, the rest left waiting. Not for a copy, nor where a root password
  // would be typed on the card.
  const tryFirst = many && !p.copy && !many.some((m) => m.as_root && m.password !== "none") ? many[0] : null;
  // A copy_files request (#159): its own words in place of a command.
  const copy = p.copy ? copyCard(p.copy) : null;
  // The fields: Enter does nothing, and no key in them reaches the app.
  const fieldKeys = (e: React.KeyboardEvent) => {
    e.stopPropagation();
    if (e.key === "Enter") e.preventDefault();
  };
  const link = "text-[10.5px] text-zinc-400 hover:text-white underline-offset-2 hover:underline text-left";
  const field = "w-full h-7 px-2 bg-black/40 border border-white/10 rounded-md font-mono text-[11px] text-zinc-100 outline-none focus:border-primary/50 placeholder:text-zinc-600";
  return (
    <div ref={ref} className="m-2 rounded-xl border border-primary/30 bg-primary/[0.06] p-3 space-y-2">
      {copy ? (
        <div className="text-[11.5px] text-zinc-300 space-y-1">
          <div>
            <span className="font-bold text-white">{p.tab_label}</span> {copy.wants}{" "}
            {many ? <span className="font-bold text-white">{many.length} servers</span> : (
              <NoFocusButton onPick={() => onGoToServer(p.session_id)} className="font-bold text-white hover:underline">{p.server}</NoFocusButton>
            )}
            {!many && p.user && <> as <span className={`font-bold ${loginIsRoot ? "text-amber-300" : "text-white"}`}>{p.user}</span></>}
          </div>
          {many && (
            <ul className="space-y-0.5">
              {many.map((m) => (
                <li key={m.id} className="text-[11px]">
                  <NoFocusButton onPick={() => onGoToServer(m.session_id)} className="font-bold text-white hover:underline">{m.server}</NoFocusButton>
                  {m.user && <> as <span className={`font-bold ${m.user === "root" ? "text-amber-300" : "text-zinc-200"}`}>{m.user}</span></>}
                  {m.copy?.into && <span className="text-zinc-500"> → <span className="font-mono text-zinc-300 break-all">{showPlainly(m.copy.into)}</span></span>}
                  {m.note && <span className="text-zinc-500"> · {m.note}</span>}
                </li>
              ))}
            </ul>
          )}
        </div>
      ) : many ? (
        <div className="text-[11.5px] text-zinc-300 space-y-1">
          <div>
            <span className="font-bold text-white">{p.tab_label}</span> wants to run this on{" "}
            <span className="font-bold text-white">{many.length} servers</span>
            {p.timeout_secs !== 60 && <span className="text-zinc-500"> · stops after {p.timeout_secs}s on each</span>}
          </div>
          <ul className="space-y-0.5">
            {many.map((m) => (
              <li key={m.id} className="text-[11px]">
                <NoFocusButton onPick={() => onGoToServer(m.session_id)} className="font-bold text-white hover:underline">{m.server}</NoFocusButton>
                {m.user && <> as <span className={`font-bold ${m.user === "root" ? "text-amber-300" : "text-zinc-200"}`}>{m.user}</span></>}
                {m.ask_rule
                  ? <span className="text-amber-300"> · asks because of your always-ask rule <code className="text-amber-200">{m.ask_rule}</code></span>
                  : m.note && <span className="text-zinc-500"> · {m.note}</span>}
              </li>
            ))}
          </ul>
        </div>
      ) : (
      <div className="text-[11.5px] text-zinc-300">
        <span className="font-bold text-white">{p.tab_label}</span> wants to {p.follow ? "follow" : "run"} on{" "}
        <NoFocusButton onPick={() => onGoToServer(p.session_id)} className="font-bold text-white hover:underline">{p.server}</NoFocusButton>
        {p.as_root ? (
          <> as <span className="font-bold text-amber-300">root</span>{!loginIsRoot && <span className="text-zinc-400"> (via {p.root_via ?? "dzdo or sudo"})</span>}</>
        ) : p.user && <> as <span className={`font-bold ${loginIsRoot ? "text-amber-300" : "text-white"}`}>{p.user}</span></>}
        {p.follow
          ? <span className="text-zinc-500"> · {followLimit(p)}</span>
          : p.timeout_secs !== 60 && <span className="text-zinc-500"> · stops after {p.timeout_secs}s</span>}
      </div>
      )}
      {(many ? many.some((m) => m.root) : p.root) && (
        <div className="flex items-start gap-1.5 text-[11px] text-amber-300">
          <ShieldAlert size={13} className="shrink-0 mt-px" />
          <span>
            {many
              ? "Runs as root on any server above logged in as root; and it asks for root (sudo, dzdo, su, doas or pkexec) where those need no password."
              : loginIsRoot
              ? "Runs as root: this server's tab is logged in as root."
              : p.as_root
                ? "The AI asks to run this as root. Submarine runs it through the server's sudo or dzdo, and gives any password only to their own prompt. The AI never sees it."
                : "Asks for root (sudo, dzdo, su, doas or pkexec). Where those need no password, it runs as root and nothing asks first."}
          </span>
        </div>
      )}
      {hasHidden(p.command) && (
        <div className="flex items-start gap-1.5 text-[11px] text-amber-300">
          <ShieldAlert size={13} className="shrink-0 mt-px" />
          <span>It has hidden or control characters, shown below as ⟨U+…⟩.</span>
        </div>
      )}
      {!many && p.note && (
        <div className="flex items-start gap-1.5 text-[11px] text-amber-300">
          <ShieldAlert size={13} className="shrink-0 mt-px" />
          <span>{p.note}</span>
        </div>
      )}
      {!many && p.ask_rule && (
        <div className="flex items-start gap-1.5 text-[11px] text-amber-300">
          <ShieldAlert size={13} className="shrink-0 mt-px" />
          <span>Asks because of your always-ask rule <code className="text-amber-200">{p.ask_rule}</code>.</span>
        </div>
      )}
      {copy ? (
        <div className="rounded-lg bg-black/50 border border-white/10 p-2 space-y-1 text-[11px]">
          {copy.rows.map((r) => (
            <div key={r.label}>
              <span className="text-zinc-500">{r.label}: </span>
              {r.path
                ? <span className="font-mono text-zinc-100 break-all select-text">{showPlainly(r.value)}</span>
                : <span className="text-zinc-100">{r.value}</span>}
            </div>
          ))}
          {!many && p.copy?.into && (
            <div>
              <span className="text-zinc-500">This server's copy: </span>
              <span className="font-mono text-zinc-100 break-all select-text">{showPlainly(p.copy.into)}</span>
            </div>
          )}
          {copy.notes.map((n) => <div key={n} className="text-zinc-400">{n}</div>)}
        </div>
      ) : (
      /* The whole command, never cut off. */
      <pre className="whitespace-pre-wrap break-all rounded-lg bg-black/50 border border-white/10 p-2 font-mono text-[11.5px] text-zinc-100 select-text">
        {p.follow && <span className="font-sans font-bold text-primary">Follow: </span>}{showPlainly(p.command)}
      </pre>
      )}
      {p.follow && (
        <p className="text-[11px] text-zinc-400 leading-snug">
          It keeps running {followLimit(p)}, and the AI reads its output as it grows. It also stops after 30 minutes the AI doesn't read it,
          or when you press Stop on it below.
        </p>
      )}
      {asksPassword && (
        <div className="space-y-1">
          {p.password === "wrong" && (
            <p className="text-[11px] text-red-300 leading-snug">That password didn't work, and counted as one try. Type it again, or deny.</p>
          )}
          {p.password === "needed" && (
            <p className="text-[11px] text-amber-300 leading-snug">{passwordAsk(p).line}</p>
          )}
          <input
            type="password"
            value={password}
            onChange={(e) => setPassword(e.target.value)}
            onKeyDown={fieldKeys}
            autoComplete="off"
            autoCorrect="off"
            autoCapitalize="off"
            spellCheck={false}
            name={`ai-root-${p.id}`}
            placeholder={passwordAsk(p).placeholder}
            aria-label={passwordAsk(p).label}
            className={`${field} font-sans`}
          />
          <p className="text-[10px] text-zinc-500 leading-snug">
            Kept for this AI tab and server until access ends. It goes only to dzdo's or sudo's own prompt, never to the AI or the logs.
            It's only as safe as the server account, though: a program running as that account could catch it. A sudoers rule that
            needs no password for the commands you want is safer.
          </p>
        </div>
      )}
      <div className="flex gap-2">
        <NoFocusButton
          onPick={allow}
          onDown={down}
          accept={accept}
          className="flex-1 h-8 rounded-lg bg-primary/15 border border-primary/40 text-primary text-[11px] font-bold uppercase tracking-wider hover:bg-primary hover:text-zinc-950 flex items-center justify-center gap-1.5"
        >
          <Check size={13} /> {many ? `Allow on ${many.length} servers` : "Allow"}
        </NoFocusButton>
        <NoFocusButton
          onPick={() => decide(false)}
          onDown={down}
          accept={accept}
          className="flex-1 h-8 rounded-lg bg-zinc-900 border border-white/10 text-zinc-300 text-[11px] font-bold uppercase tracking-wider hover:border-red-400/50 hover:text-red-300 flex items-center justify-center gap-1.5"
        >
          <X size={13} /> Deny
        </NoFocusButton>
      </div>
      <div className="flex flex-col items-start gap-1">
        {tryFirst && (
          <NoFocusButton
            onPick={() => act("ai_tab_decide", { id: tryFirst.id, allow: true, note: null, password: null })}
            onDown={down}
            accept={accept}
            title={`Runs it on ${tryFirst.server} only. Its result shows in this panel, and the other servers keep waiting here for your Allow or Deny. The AI hears back once you've answered for all of them.`}
            className={`${link} flex items-center gap-1`}
          >
            <Check size={11} className="shrink-0" /> Try on {tryFirst.server} first, then decide on the other {many!.length - 1}
          </NoFocusButton>
        )}
        {!many && p.can_allow_always && extra !== "rule" && (
          <NoFocusButton onPick={() => setExtra("rule")} className={link}>Always allow this command here…</NoFocusButton>
        )}
        {extra === "rule" && (
          <div className="w-full space-y-1.5 rounded-lg border border-white/10 bg-black/20 p-2">
            <div className="flex flex-wrap items-center justify-between gap-1.5">
              <div className="text-[10.5px] text-zinc-400">
                Always allow on {hasFolder && ruleScope === "folder" ? `folder “${p.folder_name}”` : p.server}:
              </div>
              {hasFolder && (
                <div className="inline-flex rounded-md border border-white/10 overflow-hidden text-[10px]">
                  <NoFocusButton
                    onPick={() => setRuleScope("server")}
                    className={`px-1.5 py-0.5 ${ruleScope === "server" ? "bg-primary/20 text-primary font-semibold" : "text-zinc-400 hover:text-white"}`}
                  >
                    This server
                  </NoFocusButton>
                  <NoFocusButton
                    onPick={() => setRuleScope("folder")}
                    className={`px-1.5 py-0.5 border-l border-white/10 ${ruleScope === "folder" ? "bg-primary/20 text-primary font-semibold" : "text-zinc-400 hover:text-white"}`}
                  >
                    Folder
                  </NoFocusButton>
                </div>
              )}
            </div>
            <input value={rule} onChange={(e) => setRule(e.target.value)} onKeyDown={fieldKeys} spellCheck={false} aria-label="The command to always allow" className={field} />
            {suggested && suggested !== rule.trim() && (
              <div className="flex items-center gap-1.5 text-[10px] text-zinc-400">
                <span>Pattern:</span>
                <NoFocusButton
                  onPick={() => setRule(suggested)}
                  className="px-1.5 py-0.5 rounded border border-primary/30 bg-primary/10 text-primary font-mono hover:bg-primary/20"
                >
                  {suggested}
                </NoFocusButton>
              </div>
            )}
            <p className="text-[10.5px] text-zinc-500 leading-snug">
              Exactly this command. End it with <code>&nbsp;*</code> to allow any arguments.
              {level < 2 && " This server asks every time now: saving also sets it to “Run my allowed commands, ask for the rest”."}
            </p>
            {globAsRule ? (
              <p className="text-[10.5px] text-red-300 leading-snug">
                This command ends with *, which as a rule would allow more than this command. Edit it first.
              </p>
            ) : runner ? (
              <p className="text-[10.5px] text-red-300 font-semibold leading-snug">{runner}</p>
            ) : rule.trim().endsWith("*") && <p className="text-[10.5px] text-amber-300 leading-snug">{WILDCARD_WARNING}</p>}
            <div className="flex gap-2">
              <NoFocusButton
                onPick={() => {
                  if (globAsRule) return;
                  if (runner && confirmed !== rule) { setConfirmed(rule); confirmedAt.current = performance.now(); return; }
                  if (runner && performance.now() - confirmedAt.current < SETTLE_MS) return;
                  act("ai_allow_always", { id: p.id, pattern: rule, confirmRunner: !!runner, scope: hasFolder ? ruleScope : "server" });
                }}
                onDown={down}
                accept={accept}
                className={`h-7 px-2.5 rounded-md bg-primary/15 border border-primary/40 text-primary text-[10.5px] font-bold uppercase tracking-wider hover:bg-primary hover:text-zinc-950 ${globAsRule ? "opacity-40 pointer-events-none" : ""}`}
              >
                {runner && confirmed === rule ? "Yes, allow any command this way" : "Save and allow"}
              </NoFocusButton>
              <NoFocusButton onPick={() => setExtra(null)} className="h-7 px-2.5 rounded-md border border-white/10 text-zinc-400 text-[10.5px] font-bold uppercase tracking-wider hover:text-white">
                Cancel
              </NoFocusButton>
            </div>
          </div>
        )}
        {grant && (
          <NoFocusButton
            onPick={() => act("ai_allow_non_root", grant)}
            onDown={down}
            accept={accept}
            title={(many
              ? "Runs this and subsequent non-root commands on these servers for 15 minutes without asking. Root requests and your always-ask list still ask."
              : "Runs this and subsequent non-root commands on this server for 15 minutes without asking. Root requests and your always-ask list still ask.") + " " + STEERED_BY_OUTPUT}
            className={`${link} flex items-center gap-1`}
          >
            <Clock size={11} className="shrink-0" /> {many ? `Allow non-root on these ${many.length} servers for 15 min` : "Allow non-root here for 15 min"}
          </NoFocusButton>
        )}
        <NoFocusButton
          onPick={() => {
            if (many && p.group) {
              act("ai_allow_session_group", { group: p.group.id });
              return;
            }
            const typed = asksPassword ? password : "";
            setPassword("");
            act("ai_allow_session", { id: p.id, password: typed || null });
          }}
          onDown={down}
          accept={accept}
          title={(many
            ? "Runs this, and what this AI tab asks for on these servers from now on, without asking, but for your always-ask list. Ends when the AI tab closes, or a server stops being shared."
            : "Runs this, and what this AI tab asks for on this server from now on, without asking, but for your always-ask list. Ends when the AI tab closes, or the server stops being shared.") + " " + STEERED_BY_OUTPUT}
          className={`${link} flex items-center gap-1`}
        >
          <Zap size={11} className="shrink-0" /> {many ? `Allow everything on these ${many.length} servers until this AI tab closes` : "Allow everything here until this AI tab closes"}
        </NoFocusButton>
        {extra !== "note" && (
          <NoFocusButton onPick={() => setExtra("note")} className={link}>Deny with a note…</NoFocusButton>
        )}
        {extra === "note" && (
          <div className="w-full space-y-1.5 rounded-lg border border-white/10 bg-black/20 p-2">
            <input
              value={note}
              onChange={(e) => setNote(e.target.value)}
              onKeyDown={fieldKeys}
              maxLength={500}
              placeholder="Why, so the AI can try another way"
              aria-label="A note for the AI"
              className={`${field} font-sans`}
            />
            <div className="flex gap-2">
              <NoFocusButton
                onPick={() => decide(false, note)}
                onDown={down}
                accept={accept}
                className="h-7 px-2.5 rounded-md bg-zinc-900 border border-white/10 text-zinc-300 text-[10.5px] font-bold uppercase tracking-wider hover:border-red-400/50 hover:text-red-300"
              >
                Deny with this note
              </NoFocusButton>
              <NoFocusButton onPick={() => setExtra(null)} className="h-7 px-2.5 rounded-md border border-white/10 text-zinc-400 text-[10.5px] font-bold uppercase tracking-wider hover:text-white">
                Cancel
              </NoFocusButton>
            </div>
          </div>
        )}
      </div>
    </div>
  );
};

/// A shared server's level, for its requests' cards.
export const levelOf = (snap: AiSnapshot, tabId: string, sessionId: string): number =>
  snap.tabs.find((t) => t.id === tabId)?.servers.find((s) => s.session_id === sessionId)?.level ?? 1;

const ranWithoutAsking = (why: string) => <span className="text-amber-300/90">ran without asking: {why}</span>;

const outcomeLabel = (d: AiDone) => {
  switch (d.outcome) {
    case "denied": return "denied by you";
    case "cancelled": return "cancelled";
    case "stopped": return "stopped";
    case "failed": return "couldn't run";
    default: return d.timed_out ? "timed out" : d.exit_code === null ? "ended" : `exit ${d.exit_code}`;
  }
};

/// A follow running now (#179): its server, command, how long and what
/// it's seen, with Stop. How long is counted here, every 15 seconds.
const FollowRow = ({ r, act }: { r: AiRunning; act: (cmd: string, args: Record<string, unknown>) => void }) => {
  const [now, setNow] = useState(() => Date.now());
  useEffect(() => {
    const t = window.setInterval(() => setNow(Date.now()), 15000);
    return () => window.clearInterval(t);
  }, []);
  return (
    <div className="px-3 py-2 border-t border-white/5 flex items-start gap-2">
      <Loader2 size={12} className="mt-0.5 shrink-0 animate-spin text-primary" />
      <span className="flex-1 min-w-0">
        <span className="block text-[10.5px] text-zinc-500">
          <span className="font-semibold text-zinc-300">{r.tab_label}</span> {r.server} · following · {followSoFar(r.started_at, r.follow?.bytes_seen ?? 0, now)}
          {r.ran_without_asking && <> · {ranWithoutAsking(r.ran_without_asking)}</>}
        </span>
        <span className="block font-mono text-[11px] text-zinc-200 truncate">{showPlainly(r.command)}</span>
      </span>
      <NoFocusButton
        onPick={() => act("ai_stop_follow", { id: r.id })}
        title="Stop following: end it on the server. The AI is told you stopped it."
        className="shrink-0 h-6 px-2 rounded border border-white/10 text-[10px] font-bold uppercase tracking-wider text-zinc-300 hover:border-red-400/50 hover:text-red-300 flex items-center gap-1"
      >
        <Square size={9} /> Stop
      </NoFocusButton>
    </div>
  );
};

const DoneRow = ({ d }: { d: AiDone }) => {
  const [open, setOpen] = useState(false);
  const [aiView, setAiView] = useState(false);
  // Fetched when the row is first opened (ai_output).
  const [outputs, setOutputs] = useState<{ output: string; ai_output: string } | null>(null);
  const [outputError, setOutputError] = useState<string | null>(null);
  const toggle = () => {
    if (!open && !outputs && d.outcome === "done") {
      invoke<{ output: string; ai_output: string }>("ai_output", { id: d.id }).then(setOutputs).catch((e) => setOutputError(String(e)));
    }
    setOpen((o) => !o);
  };
  const ok = d.outcome === "done" && d.exit_code === 0;
  // A follow's output went to the AI a read at a time, and isn't kept.
  const ran = d.outcome === "done" && !d.follow;
  return (
    <div className="border-t border-white/5">
      <NoFocusButton
        onPick={toggle}
        className="w-full flex items-start gap-2 px-3 py-2 text-left hover:bg-white/[0.03]"
      >
        {open ? <ChevronDown size={12} className="mt-0.5 shrink-0 text-zinc-500" /> : <ChevronRight size={12} className="mt-0.5 shrink-0 text-zinc-500" />}
        <span className="flex-1 min-w-0">
          <span className="flex items-center gap-2 text-[10.5px] text-zinc-500">
            <span className="font-semibold text-zinc-300">{d.tab_label}</span>
            <span>{d.server}</span>
            <span className="ml-auto">{time(d.at)}</span>
          </span>
          <span className="block font-mono text-[11px] text-zinc-200 truncate">{showPlainly(d.command)}</span>
          <span className={`block text-[10.5px] ${ok ? "text-emerald-400" : ran ? "text-amber-300" : "text-zinc-500"}`}>
            {d.follow ? `followed · ${d.follow.ended} · ${formatBytes(d.follow.bytes_seen)} seen` : outcomeLabel(d)}
            {d.as_root && <span className="text-amber-300"> · as root{d.root_via && ` via ${d.root_via}`}</span>}
            {d.ran_without_asking && <> · {ranWithoutAsking(d.ran_without_asking)}</>}
            {d.hidden > 0 && <span className="text-sky-300"> · {d.hidden} hidden from the AI</span>}
            {d.cut && <span> · stopped at 1 MB</span>}
          </span>
        </span>
      </NoFocusButton>
      {open && (
        <div className="px-3 pb-3 space-y-2">
          {d.error && <p className="text-[11px] text-red-400 break-words">{d.error}</p>}
          {outputError && <p className="text-[11px] text-red-400 break-words">{outputError}</p>}
          {ran && (
            <>
              <div className="flex gap-1 text-[10px] font-bold uppercase tracking-wider">
                <NoFocusButton onPick={() => setAiView(false)} className={`px-2 py-0.5 rounded ${!aiView ? "bg-white/10 text-white" : "text-zinc-500 hover:text-zinc-300"}`}>
                  Full output
                </NoFocusButton>
                <NoFocusButton onPick={() => setAiView(true)} className={`px-2 py-0.5 rounded ${aiView ? "bg-white/10 text-white" : "text-zinc-500 hover:text-zinc-300"}`}>
                  What the AI got
                </NoFocusButton>
              </div>
              {/* Text only, never HTML. */}
              <pre className="max-h-72 overflow-auto custom-scrollbar whitespace-pre-wrap break-all rounded-lg bg-black/40 border border-white/5 p-2 font-mono text-[10.5px] text-zinc-300 select-text">
                {outputs ? ((aiView ? outputs.ai_output : outputs.output) || "(no output)") : "…"}
              </pre>
            </>
          )}
        </div>
      )}
    </div>
  );
};

export const AiPanel = ({ snap, onClose, onGoToServer, shareable = [] }: {
  snap: AiSnapshot; onClose: () => void; onGoToServer: (sessionId: string) => void;
  /** The open SSH tabs that are connected, for the list of what to share (#363). */
  shareable?: { id: string; name: string }[];
}) => {
  const [error, setError] = useState<string | null>(null);
  // The AI tab whose list of servers to share is open, as Broadcast's menu (#363).
  const [picking, setPicking] = useState<string | null>(null);
  // The AI tab that also takes the tabs opened from now on (#383).
  const autoTab = useAutoShareTab();
  const run = (cmd: string, args: Record<string, unknown>) => {
    setError(null);
    invoke(cmd, args).catch((e) => setError(String(e)));
  };
  return (
    <aside
      aria-label="AI panel"
      className="w-[380px] shrink-0 min-h-0 flex flex-col bg-shade-111114 border-l border-white/10 text-[12px]"
    >
      <div className="h-11 shrink-0 px-3 flex items-center gap-2 border-b border-white/5">
        <Bot size={15} className="text-primary" />
        <span className="font-bold text-zinc-100 tracking-wide">AI</span>
        <span className="flex-1" />
        <NoFocusButton onPick={onClose} title="Close the panel" className="w-7 h-7 flex items-center justify-center rounded hover:bg-white/10 text-zinc-400 hover:text-white">
          <X size={14} />
        </NoFocusButton>
      </div>

      <div className="flex-1 min-h-0 overflow-y-auto custom-scrollbar">
        {!snap.enabled && (
          <p className="p-4 text-zinc-500 leading-relaxed">AI tools are off. Turn them on in Settings › AI tools.</p>
        )}
        {snap.enabled && snap.tabs.length === 0 && !(snap.connect_asks ?? []).length && (
          <p className="p-4 text-zinc-500 leading-relaxed">
            No AI tab is open. Start an AI tool, such as Claude Code, Codex, or Antigravity, from Home's menu (the arrow beside +), under AI tools.
          </p>
        )}

        {/* The AI tabs, what each has, and Stop. */}
        {snap.tabs.map((t) => (
          <div key={t.id}>
          <div className="px-3 py-2 border-b border-white/5 flex items-start gap-2">
            <Bot size={13} className="mt-0.5 shrink-0 text-zinc-400" />
            <div className="flex-1 min-w-0">
              <div className="font-semibold text-zinc-200">{t.label}</div>
              {t.intruder_at && (
                <div className="my-1 flex items-start gap-1.5 text-[11px] text-amber-300 leading-snug">
                  <ShieldAlert size={13} className="shrink-0 mt-px" />
                  <span>
                    Another program tried to connect as this AI tab{time(t.intruder_at) && <> at {time(t.intruder_at)}</>}, and was refused.
                    Only the AI tool in that tab should connect: another program running as you may have copied its access. If you didn't expect this, close the AI tab.
                  </span>
                </div>
              )}
              <div className="text-[11px] text-zinc-500 flex flex-wrap gap-x-2">
                {t.servers.length === 0 ? "nothing shared" : (
                  <>
                    <span>shared:</span>
                    {t.servers.map((s) => (
                      <span key={s.session_id} className="inline-flex items-center gap-0.5">
                        <NoFocusButton onPick={() => onGoToServer(s.session_id)} className="text-zinc-300 hover:text-white hover:underline">{s.name}</NoFocusButton>
                        {s.allow_all ? (
                          <NoFocusButton
                            onPick={() => run("ai_end_allow_all", { tabId: t.id, sessionId: s.session_id })}
                            title={`Everything is allowed on ${s.name} until ${t.label} closes. Click to end it.`}
                            className="text-[10px] text-amber-300 hover:text-red-300 hover:underline"
                          >
                            · end allow everything
                          </NoFocusButton>
                        ) : s.allow_non_root_mins ? (
                          <NoFocusButton
                            onPick={() => run("ai_end_allow_all", { tabId: t.id, sessionId: s.session_id })}
                            title={`Non-root commands are allowed on ${s.name} for about ${s.allow_non_root_mins} min. Click to end it.`}
                            className="text-[10px] text-emerald-300 hover:text-red-300 hover:underline"
                          >
                            · non-root {s.allow_non_root_mins}m · end
                          </NoFocusButton>
                        ) : null}
                        <NoFocusButton
                          onPick={() => run("ai_unshare", { sessionId: s.session_id, tabId: t.id })}
                          title={`Stop sharing ${s.name} with ${t.label}`}
                          className="text-zinc-600 hover:text-red-400"
                        >
                          <X size={10} />
                        </NoFocusButton>
                      </span>
                    ))}
                  </>
                )}
              </div>
            </div>
            <NoFocusButton
              onPick={() => setPicking((p) => (p === t.id ? null : t.id))}
              title={`Choose which open servers ${t.label} may ask to run commands on`}
              className={`shrink-0 h-6 px-2 rounded border text-[10px] font-bold uppercase tracking-wider flex items-center gap-1 ${
                picking === t.id ? "border-primary/50 text-primary" : "border-white/10 text-zinc-300 hover:border-primary/40 hover:text-primary"
              }`}
            >
              Servers {sharedOf(shareable, t).length}/{shareable.length}
              {picking === t.id ? <ChevronUp size={11} /> : <ChevronDown size={11} />}
            </NoFocusButton>
            <NoFocusButton
              onPick={() => { if (autoTab === t.id) setAutoShare(null); run("ai_tab_stop", { tabId: t.id }); }}
              title={`Stop: share nothing more with ${t.label}, and cancel what it asked for`}
              className="shrink-0 h-6 px-2 rounded border border-white/10 text-[10px] font-bold uppercase tracking-wider text-zinc-300 hover:border-red-400/50 hover:text-red-300 flex items-center gap-1"
            >
              <Square size={9} /> Stop
            </NoFocusButton>
          </div>
          {picking === t.id && (
            <ServerPicks
              tab={t}
              open={shareable}
              disabled={false}
              onShare={(tabs) => run("ai_share_many", { tabId: t.id, tabs: tabs.map((x) => ({ sessionId: x.id, name: x.name })) })}
              onUnshare={(ids) => run("ai_unshare_many", { sessionIds: ids, tabId: t.id })}
            />
          )}
          </div>
        ))}

        {/* Waiting for you. */}
        {(snap.connect_asks ?? []).map((a) => <ConnectAskCard key={a.tab_id} a={a} act={run} />)}
        {(snap.server_asks ?? []).map((a) => <ServerAskCard key={a.id} a={a} act={run} />)}
        {(() => {
          const cards = cardsOf(snap.pending);
          const roCards = cards.filter(({ members }) => members.every((m) => m.is_read_only));
          const roIds = roCards.flatMap(({ members }) => members.map((m) => m.id));
          return (
            <>
              {roCards.length >= 2 && (
                <div className="mx-2 mt-2 flex items-center justify-between gap-2 rounded-lg border border-emerald-400/30 bg-emerald-400/[0.06] px-2.5 py-1.5">
                  <span className="text-[11px] text-emerald-200">{roCards.length} read-only requests waiting</span>
                  <NoFocusButton
                    onPick={() => run("ai_allow_all_read_only", { ids: roIds })}
                    className="h-6 px-2.5 rounded bg-emerald-500/20 border border-emerald-400/40 text-emerald-200 text-[10.5px] font-bold uppercase tracking-wider hover:bg-emerald-500 hover:text-zinc-950 flex items-center gap-1"
                  >
                    <Check size={11} /> Allow all {roCards.length} read-only
                  </NoFocusButton>
                </div>
              )}
              {cards.map(({ p, members }) => (
                <PendingCard
                  key={`${p.id}:${p.asked_at}`}
                  p={p}
                  members={members}
                  level={levelOf(snap, p.tab_id, p.session_id)}
                  decide={(allow, note, password) => members.length > 1 && p.group
                    ? run("ai_decide_group", { group: p.group.id, allow, note: note ?? null })
                    : run("ai_tab_decide", { id: p.id, allow, note: note ?? null, password: password || null })}
                  act={run}
                  onGoToServer={onGoToServer}
                />
              ))}
            </>
          );
        })()}

        {/* Running now. */}
        {snap.running.map((r) => r.follow ? <FollowRow key={r.id} r={r} act={run} /> : (
          <div key={r.id} className="px-3 py-2 border-t border-white/5 flex items-start gap-2">
            <Loader2 size={12} className="mt-0.5 shrink-0 animate-spin text-primary" />
            <span className="flex-1 min-w-0">
              <span className="block text-[10.5px] text-zinc-500">
                <span className="font-semibold text-zinc-300">{r.tab_label}</span> {r.server} · running
                {r.as_root && <span className="text-amber-300"> · as root{r.root_via && ` via ${r.root_via}`}</span>}
                {r.ran_without_asking && <> · {ranWithoutAsking(r.ran_without_asking)}</>}
              </span>
              <span className="block font-mono text-[11px] text-zinc-200 truncate">{showPlainly(r.command)}</span>
            </span>
          </div>
        ))}

        {snap.history.map((d) => <DoneRow key={d.id} d={d} />)}
      </div>

      {error && <p className="shrink-0 px-3 py-2 text-[11px] text-red-400 border-t border-white/5">{error}</p>}
      <p className="shrink-0 px-3 py-2 text-[10px] text-zinc-600 leading-snug border-t border-white/5">
        The AI gets output with known secrets hidden: private keys, password and token values, password hashes, access keys,
        passwords in URLs. The filter catches common shapes, not everything.
        {snap.audit_log && <> Every request is logged in {snap.audit_log}.</>}
      </p>
    </aside>
  );
};

export default AiPanel;
