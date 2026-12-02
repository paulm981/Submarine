// The page's tests. From the repository root: npm --prefix tools/test ci once,
// then npm --prefix tools/test test (type check, then vitest).

import { describe, expect, it } from "vitest";
import { AI_LEVELS, AI_STARTER_PACKS, NON_ROOT_GRANT_MINS, SHARE_ALL_MAX, aiMarker, shareAllOf, cardsOf, heldMay, loosestShare, copyCard, followLimit, followSoFar, levelTitle, nonRootGrant, passwordAsk, pickFrom, runnerWarning, serverTarget, sharedWith, suggestPattern, trustTargetFor, waitingFor, type AiCopy, type AiPending, type AiTab, type AiServer, type AiServerAsk, type AiServerCandidate, type AiSnapshot } from "../../src/util/ai";

const pending = (id: number, group: { id: number; size: number } | null = null): AiPending => ({
  id, tab_id: "t", tab_label: "AI", session_id: `s${id}`, server: `srv${id}`, user: null, command: "uptime",
  root: false, as_root: false, root_via: null, password: "none", timeout_secs: 60, asked_at: "", server_id: null,
  ask_rule: null, can_allow_always: true, note: null, group, copy: null, follow: false,
});

const server = (over: Partial<AiServer> = {}): AiServer => ({
  session_id: "s1", name: "web", server_id: 7, allow_all: false, level: 1, root_via: null, ...over,
});

describe("cardsOf", () => {
  it("shows one card per request when none is grouped", () => {
    const cards = cardsOf([pending(1), pending(2)]);
    expect(cards.map((c) => c.p.id)).toEqual([1, 2]);
    expect(cards.every((c) => c.members.length === 1)).toBe(true);
  });

  it("puts a request on several servers on one card, where its first is", () => {
    const g = { id: 9, size: 3 };
    const cards = cardsOf([pending(1, g), pending(2), pending(3, g), pending(4, g)]);
    expect(cards.map((c) => c.p.id)).toEqual([1, 2]);
    expect(cards[0].members.map((m) => m.id)).toEqual([1, 3, 4]);
  });

  it("keeps two groups apart", () => {
    const cards = cardsOf([pending(1, { id: 1, size: 2 }), pending(2, { id: 2, size: 2 }), pending(3, { id: 1, size: 2 })]);
    expect(cards.map((c) => c.members.map((m) => m.id))).toEqual([[1, 3], [2]]);
  });

  it("shows nothing for nothing", () => {
    expect(cardsOf([])).toEqual([]);
  });
});

describe("waitingFor (#198's review)", () => {
  const ask = (id: number, tab_id: string): AiServerAsk => ({
    id, tab_id, tab_label: "Claude", asked: "web1", server_id: 1, server_name: "web1", many: false, asked_at: "",
  });
  it("counts a request for a server with the AI tab's requests, a group once", () => {
    const g = { id: 9, size: 2 };
    // pending() is AI tab "t"'s.
    const ai = { pending: [pending(1), pending(2, g), pending(3, g)], server_asks: [ask(4, "t"), ask(5, "other")] };
    expect(waitingFor(ai, "t")).toBe(3);
    expect(waitingFor(ai, "other")).toBe(1);
    expect(waitingFor({ pending: [], server_asks: undefined as unknown as AiServerAsk[] }, "t")).toBe(0);
  });
});

describe("several saved servers with the name (#230)", () => {
  const c = (id: number, open: boolean, extra: Partial<AiServerCandidate> = {}): AiServerCandidate => ({
    id, name: "app", folder: "", user: "ops", host: `10.0.0.${id}`, port: 22, open, ...extra,
  });
  it("offers those open now first, in the order Rust sent", () => {
    const list = pickFrom({ candidates: [c(3, true), c(1, true), c(2, false), c(4, false)], more: 0 });
    expect(list.open.map((x) => x.id)).toEqual([3, 1]);
    expect(list.others.map((x) => x.id)).toEqual([2, 4]);
    expect(list.unlisted).toBeNull();
  });
  it("is a plain list when none is open, and says how many it doesn't list", () => {
    const list = pickFrom({ candidates: [c(1, false), c(2, false)], more: 5 });
    expect(list.open).toEqual([]);
    expect(list.others.length).toBe(2);
    expect(list.unlisted).toBe("and 5 more: share the one you mean from its tab.");
  });
  it("takes a card from before #230", () => {
    expect(pickFrom({})).toEqual({ open: [], others: [], unlisted: null });
  });
  it("shows where each connects to, leaving out what isn't saved", () => {
    expect(serverTarget(c(1, false))).toBe("ops@10.0.0.1:22");
    expect(serverTarget(c(1, false, { user: "", port: null }))).toBe("10.0.0.1");
  });
});

describe("copyCard", () => {
  const push: AiCopy = {
    direction: "push", source: "/home/me/app", destination: "~/releases", replace: false, into: null,
    local: { is_dir: true, files: 1200, bytes: 3 * 1024 * 1024, folders: 4, links_skipped: 0, others_skipped: 0 },
  };
  const row = (c: AiCopy, label: string) => copyCard(c).rows.find((r) => r.label === label)?.value;

  it("says what a push sends, from where, to where", () => {
    const card = copyCard(push);
    expect(card.wants).toBe("wants to copy files to");
    expect(row(push, "From this computer")).toBe("/home/me/app");
    expect(row(push, "To, on each server")).toBe("~/releases");
    expect(row(push, "What")).toBe(`A folder: ${(1200).toLocaleString()} files, 3.0 MB`);
    expect(row(push, "Already there")).toBe("Left as they are");
    expect(card.rows.filter((r) => r.path).map((r) => r.value)).toEqual(["/home/me/app", "~/releases"]);
    expect(card.notes).toEqual([]);
  });

  it("says when files are replaced, and when links are left out", () => {
    const one = { ...push, replace: true, local: { ...push.local!, is_dir: false, files: 1, bytes: 5, links_skipped: 2 } };
    expect(row(one, "What")).toBe("1 file, 5 bytes");
    expect(row(one, "Already there")).toBe("Replaced");
    expect(copyCard(one).notes).toEqual([
      "Files of the same name already on the servers are replaced.",
      "2 links inside are left out: links on this computer aren't followed.",
    ]);
  });

  it("says a pull finds what it copies when it runs, and replaces nothing here", () => {
    const pull: AiCopy = { direction: "pull", source: "/var/log/nginx", destination: "/home/me/AI", replace: false, local: null, into: "/home/me/AI/web" };
    const card = copyCard(pull);
    expect(card.wants).toBe("wants to copy files from");
    expect(row(pull, "From each server")).toBe("/var/log/nginx");
    expect(row(pull, "To this computer")).toBe("/home/me/AI");
    expect(row(pull, "What")).toBe("Found when it runs");
    expect(row(pull, "Already there")).toContain("nothing on this computer is replaced");
    expect(card.notes[0]).toContain("a folder of its own");
  });
});

describe("runnerWarning", () => {
  it("warns about a wildcard after a command that runs other commands", () => {
    for (const p of ["timeout *", "env*", "  xargs  * ", "bash -c *","kubectl exec *"]) {
      expect(runnerWarning(p), p).toContain("lets the AI run any command");
    }
  });

  it("sees through a path, quotes, letter case and a Windows extension", () => {
    for (const p of ["/usr/bin/env *", `"bash" *`, "C:\\Windows\\System32\\cmd.exe *", "PowerShell *", "python3 *", "python3.12 -c *"]) {
      expect(runnerWarning(p), p).not.toBeNull();
    }
  });

  it("says nothing for an ordinary command, or a rule without a wildcard", () => {
    for (const p of ["ls *", "systemctl status *", "timeout 5 uptime", "bash", "*", "   ", "cat /var/log/*"]) {
      expect(runnerWarning(p), p).toBeNull();
    }
  });

  it("quotes the rule as typed, trimmed", () => {
    expect(runnerWarning("  nohup * ")).toBe("`nohup *` lets the AI run any command, as root too where sudo needs no password.");
  });
});

describe("approval levels", () => {
  it("marks a tab only where commands run without asking", () => {
    expect(aiMarker({ level: 1, allow_all: false })).toBeNull();
    expect(aiMarker({ level: 2, allow_all: false })).toBe("AI: allowed commands run");
    expect(aiMarker({ level: 3, allow_all: false })).toBe("AI: runs without asking");
    expect(aiMarker({ level: 4, allow_all: false, reads_alone: true })).toBe("AI: read-only commands run");
    // Where the OS isn't known, or is Windows, only the allow list runs.
    expect(aiMarker({ level: 4, allow_all: false, reads_alone: false })).toBe("AI: allowed commands run");
    expect(aiMarker({ level: 4, allow_all: false })).toBe("AI: allowed commands run");
    // "Allow everything here" outranks the level.
    expect(aiMarker({ level: 1, allow_all: true })).toBe("AI: runs without asking");
  });

  it("shows the read-only level (stored as 4) between the allowed commands and run anything", () => {
    expect(AI_LEVELS.map((l) => l.level)).toEqual([1, 2, 4, 3]);
    expect(levelTitle(4)).toBe("Run commands that only read, ask before changes");
  });

  it("says what a held move lets the AI do, the read-only level as itself", () => {
    expect(heldMay({ level: 3, allow: 2 })).toBe("the AI may run anything without asking");
    expect(heldMay({ level: 4, allow: 0 })).toBe("the AI may run commands that only read without asking");
    expect(heldMay({ level: 2, allow: 0, change: "added" })).toBe("the AI may run your allowed commands without asking");
    expect(heldMay({ level: 2, allow: 1 })).toBe("the AI may run 1 more allowed command without asking");
    expect(heldMay({ level: 2, allow: 0 })).toBe("the AI may do more without asking");
  });

  it("marks a tab by the share that runs the most without asking", () => {
    const at = (level: number, allow_all = false) => ({ level, allow_all });
    expect(loosestShare([at(1), at(1)])).toBeNull();
    expect(loosestShare([at(1), at(2)])).toEqual(at(2));
    expect(loosestShare([at(2), at(4), at(1)])).toEqual(at(4));
    expect(loosestShare([at(4), at(3)])).toEqual(at(3));
    expect(loosestShare([at(3), at(1, true)])).toEqual(at(1, true));
    // A level this page doesn't know runs nothing without asking.
    expect(loosestShare([at(9)])).toBeNull();
  });

  it("names a level, and an unknown one as the safest", () => {
    expect(levelTitle(2)).toBe("Run my allowed commands, ask for the rest");
    expect(levelTitle(0)).toBe("Ask every time");
    expect(levelTitle(99)).toBe("Ask every time");
  });

  it("edits a saved server's own level, and the default for a quick connect", () => {
    expect(trustTargetFor(server())).toEqual({ scope: "server", id: 7, name: "web" });
    expect(trustTargetFor(server({ server_id: null }))).toEqual({ scope: "default", id: 0, name: "every server" });
  });
});

describe("sharedWith", () => {
  it("lists the AI tabs a server's tab is shared with", () => {
    const snap: AiSnapshot = {
      enabled: true, pending: [], server_asks: [], running: [], history: [], audit_log: null,
      tabs: [
        { id: "a", label: "A", intruder_at: null, servers: [server({ session_id: "s1" })] },
        { id: "b", label: "B", intruder_at: null, servers: [server({ session_id: "s2" })] },
        { id: "c", label: "C", intruder_at: null, servers: [server({ session_id: "s2" }), server({ session_id: "s1" })] },
      ],
    };
    expect(sharedWith(snap, "s1").map((t) => t.id)).toEqual(["a", "c"]);
    expect(sharedWith(snap, "s3")).toEqual([]);
  });
});

// A follow (#179): its card says it keeps running, and the panel how long
// it's run and what it's seen.
describe("follows", () => {
  it("says it keeps running, at most its life", () => {
    expect(followLimit({ timeout_secs: 7200 })).toBe("until stopped (at most 2 h)");
    expect(followLimit({ timeout_secs: 5400 })).toBe("until stopped (at most 90 min)");
  });
  it("says how long it has run and what it has seen", () => {
    const start = "2026-01-01T10:00:00Z";
    const at = (mins: number) => new Date(start).getTime() + mins * 60000;
    expect(followSoFar(start, 0, at(0.5))).toMatch(/^under a minute · /);
    expect(followSoFar(start, 2048, at(12))).toMatch(/^12 min · .+ seen$/);
    expect(followSoFar(start, 0, at(75))).toMatch(/^1 h 15 min · /);
    expect(followSoFar("not a date", 0, at(5))).toMatch(/^under a minute/);
  });
});

describe("the password a card as root asks for (#232)", () => {
  const card = (over: Partial<AiPending>): AiPending => ({ ...pending(1), server: "web1", as_root: true, root: true, ...over });

  it("is the login's own, for the tool that asked", () => {
    const ask = passwordAsk(card({ user: "bob", root_via: "dzdo", password: "needed" }));
    expect(ask.line).toBe("web1 asks for your password for bob (dzdo asks for it).");
    expect(ask.placeholder).toBe("Your password for bob");
    expect(ask.label).toBe("Your password for bob on web1, for dzdo");
  });

  it("names dzdo or sudo while neither has asked yet", () => {
    const ask = passwordAsk(card({ user: "bob", password: "optional" }));
    expect(ask.placeholder).toBe("Your password for bob, if dzdo or sudo asks (else leave empty)");
    expect(ask.label).toBe("Your password for bob on web1, for dzdo or sudo");
  });

  it("works without the login's name", () => {
    expect(passwordAsk(card({ root_via: "sudo", password: "needed" })).line).toBe("web1 asks for your login's password (sudo asks for it).");
  });

  it("never says root password", () => {
    for (const password of ["optional", "needed", "wrong"] as const) {
      for (const root_via of [null, "dzdo", "sudo"]) {
        const ask = passwordAsk(card({ user: "bob", root_via, password }));
        expect(`${ask.line} ${ask.placeholder} ${ask.label}`.toLowerCase()).not.toContain("root password");
      }
    }
    expect(AI_LEVELS.map((l) => l.text).join(" ").toLowerCase()).not.toContain("root password");
  });
});

describe("approval fatigue helpers (#291)", () => {
  it("suggests clean wildcard patterns for common diagnostic prefixes, never runners", () => {
    expect(suggestPattern("systemctl status nginx")).toBe("systemctl status *");
    expect(suggestPattern("docker-compose logs --tail 50 web")).toBe("docker-compose logs *");
    expect(suggestPattern("journalctl -u nginx -n 20")).toBe("journalctl *");
    expect(suggestPattern("uptime")).toBeNull();
    expect(suggestPattern("bash -c id")).toBeNull();
    expect(suggestPattern("docker compose logs --tail 50 web")).toBeNull();
    expect(suggestPattern("systemctl status nginx && rm -rf /")).toBeNull();
    expect(suggestPattern("docker logs *")).toBeNull();
  });

  it("starter rule packs never trigger runnerWarning", () => {
    expect(AI_STARTER_PACKS.length).toBeGreaterThanOrEqual(3);
    for (const pack of AI_STARTER_PACKS) {
      for (const p of pack.patterns) {
        expect(runnerWarning(p), p).toBeNull();
      }
    }
  });

  it("shows non-root timer in marker and ranks it above read-only but below allow_all", () => {
    expect(aiMarker({ level: 1, allow_all: false, allow_non_root_mins: 15 })).toBe("AI: non-root allowed (15m)");
    expect(aiMarker({ level: 1, allow_all: true, allow_non_root_mins: 15 })).toBe("AI: runs without asking");
    const ro = { level: 4, allow_all: false };
    const nr = { level: 1, allow_all: false, allow_non_root_mins: 12 };
    const all = { level: 1, allow_all: true };
    expect(loosestShare([ro, nr])).toEqual(nr);
    expect(loosestShare([nr, all])).toEqual(all);
  });
});

// What the backend's own lists say (read_only.rs, trust.rs), read as text:
// the page's packs and warnings must agree with them.
const RUST = import.meta.glob<string>(["/src-tauri/src/ai_tabs/read_only.rs", "/src-tauri/src/ai_tabs/trust.rs"], { query: "?raw", import: "default", eager: true });
const READ_ONLY_RS = RUST["/src-tauri/src/ai_tabs/read_only.rs"] ?? "";
const TRUST_RS = RUST["/src-tauri/src/ai_tabs/trust.rs"] ?? "";
/** The quoted words in `text`. */
const quoted = (text: string) => [...text.matchAll(/"([^"]*)"/g)].map((m) => m[1]);
/** The words of `static|const NAME: &[&str] = &[…]` in `text`, after `from`. */
const listOf = (text: string, name: string, from = 0): string[] => {
  const m = new RegExp(`(?:static|const) ${name}: &\\[&str\\] =\\s*&\\[([^\\]]*)\\]`).exec(text.slice(from));
  if (!m) throw new Error(`no list ${name}`);
  return quoted(m[1]);
};
const after = (text: string, marker: string) => {
  const i = text.indexOf(marker);
  if (i < 0) throw new Error(`no ${marker}`);
  return i;
};

/** Whether read_only.rs lets `words` run at "Run commands that only read":
 *  its list of programs that never write, and for those that sometimes do,
 *  the words that keep them reading. */
const readOnlyRs = (() => {
  const arms = READ_ONLY_RS.slice(after(READ_ONLY_RS, "fn stage_reads("));
  const plain = new Set(quoted(arms.slice(arms.indexOf("match program.text.as_str() {"), arms.indexOf("=> true,"))));
  const systemctl = listOf(READ_ONLY_RS, "SYSTEMCTL_SHOWS");
  const journalChanges = listOf(READ_ONLY_RS, "JOURNALCTL_CHANGES");
  const ipAt = after(READ_ONLY_RS, "fn ip_shows(");
  const ipObjects = listOf(READ_ONLY_RS, "OBJECTS", ipAt);
  const ipShows = listOf(READ_ONLY_RS, "SHOWS", ipAt);
  const dockerShows = listOf(READ_ONLY_RS, "SHOWS", after(READ_ONLY_RS, "fn docker_shows("));
  const composeShows = listOf(READ_ONLY_RS, "SHOWS", after(READ_ONLY_RS, "fn compose_shows("));
  return {
    plain,
    reads: (words: string[]): boolean => {
      const [program, first, second] = words;
      if (plain.has(program)) return true;
      switch (program) {
        case "systemctl": return systemctl.includes(first);
        case "journalctl": return !words.some((w) => journalChanges.some((c) => w.startsWith(c)));
        case "ss": return !words.slice(1).some((w) => /^-[^-]*[KD]/.test(w) || w === "--kill" || w === "--diag");
        case "ip": return ipObjects.includes(first) && (second === undefined || ipShows.includes(second));
        case "docker": return dockerShows.includes(first) || (first === "compose" && composeShows.includes(second));
        case "docker-compose": return composeShows.includes(first);
        default: return false;
      }
    },
  };
})();

describe("the starter packs allow only commands that read (A2)", () => {
  // A pack's `*` can't add more than reading either: the backend's matcher
  // holds a rule that only reads to commands that only read (#320, trust.rs's
  // a_rule_that_only_reads_stays_reading).

  it("reads read_only.rs's lists", () => {
    for (const p of ["uptime", "df", "free", "ps", "cat"]) expect(readOnlyRs.plain.has(p), p).toBe(true);
    for (const p of ["tee", "rm", "awk", "env", "xargs", "curl", "docker", "systemctl"]) expect(readOnlyRs.plain.has(p), p).toBe(false);
    expect(readOnlyRs.reads(["systemctl", "status"])).toBe(true);
    expect(readOnlyRs.reads(["systemctl", "restart"])).toBe(false);
    expect(readOnlyRs.reads(["journalctl", "--vacuum-size=1M"])).toBe(false);
    expect(readOnlyRs.reads(["docker", "rm"])).toBe(false);
    expect(readOnlyRs.reads(["docker", "compose", "down"])).toBe(false);
    expect(readOnlyRs.reads(["ip", "link", "set"])).toBe(false);
    expect(readOnlyRs.reads(["ss", "-K"])).toBe(false);
  });

  it("each rule is one plain command, its wildcard only at the end after a space", () => {
    for (const pack of AI_STARTER_PACKS) {
      for (const p of pack.patterns) {
        const fixed = p.endsWith(" *") ? p.slice(0, -2) : p;
        expect(fixed, p).toMatch(/^[a-z][\w.,:/=+-]*( [\w.,:/=+-]+)*$/);
        expect(runnerWarning(p), p).toBeNull();
      }
    }
  });

  it("each rule's program, and the words it's given, only read", () => {
    const writes: string[] = [];
    for (const pack of AI_STARTER_PACKS) {
      for (const p of pack.patterns) {
        const words = p.replace(/ \*$/, "").split(" ");
        if (!readOnlyRs.reads(words)) writes.push(`${pack.label}: ${p}`);
      }
    }
    expect(writes).toEqual([]);
  });
});

describe("runnerWarning knows every runner the backend does (A4)", () => {
  it("warns for `<runner> *` for each of trust.rs's RUNNERS", () => {
    const runners = listOf(TRUST_RS, "RUNNERS");
    expect(runners.length).toBeGreaterThan(40);
    expect(runners.filter((r) => runnerWarning(`${r} *`) === null)).toEqual([]);
  });
});

describe("Allow non-root for 15 minutes (A6, A7)", () => {
  const own = (over: Partial<AiPending> = {}) => ({ ...pending(1, { id: 7, size: 3 }), ...over });

  it("asks the backend for 15 minutes, for the request or its whole group", () => {
    expect(NON_ROOT_GRANT_MINS).toBe(15);
    expect(nonRootGrant(own(), null)).toEqual({ id: 1, minutes: 15 });
    const members = [own(), own({ id: 2 }), own({ id: 3 })];
    expect(nonRootGrant(own(), members)).toEqual({ group: 7, minutes: 15 });
  });

  it("isn't offered where anything runs as root, nor on a copy", () => {
    expect(nonRootGrant(own({ root: true }), null)).toBeNull();
    expect(nonRootGrant(own({ as_root: true }), null)).toBeNull();
    expect(nonRootGrant(own(), [own(), own({ id: 2, root: true })])).toBeNull();
    expect(nonRootGrant(own(), [own({ id: 2, as_root: true }), own()])).toBeNull();
    expect(nonRootGrant(own({ copy: {} as AiCopy }), null)).toBeNull();
  });

  it("is the only way AiPanel offers it, and its words say the same time", () => {
    const panel = import.meta.glob<string>("/src/components/AiPanel.tsx", { query: "?raw", import: "default", eager: true })["/src/components/AiPanel.tsx"] ?? "";
    expect(panel.match(/ai_allow_non_root/g)).toHaveLength(1);
    expect(panel).toContain('act("ai_allow_non_root", grant)');
    expect(panel).toContain("const grant = nonRootGrant(p, many);");
    expect(panel).toMatch(/\{grant && \(\s*<NoFocusButton\s+onPick=\{\(\) => act\("ai_allow_non_root", grant\)\}/);
    const offer = panel.slice(panel.indexOf("{grant && ("), panel.indexOf("</NoFocusButton>", panel.indexOf("{grant && (")));
    const said = [...offer.matchAll(/(\d+) min(?:utes)?\b/g)].map((m) => Number(m[1]));
    expect(said.length).toBeGreaterThanOrEqual(4);
    expect(said.filter((n) => n !== NON_ROOT_GRANT_MINS)).toEqual([]);
  });
});

describe("shareAllOf (#328)", () => {
  const tab = (ids: string[]) => ({ servers: ids.map((session_id) => ({ session_id })) }) as unknown as Pick<AiTab, "servers">;
  const open = [{ id: "a" }, { id: "b" }, { id: "c" }];

  it("shares the connected tabs the AI tab doesn't have yet", () => {
    expect(shareAllOf(open, tab(["b"]), null)).toEqual([{ id: "a" }, { id: "c" }]);
    expect(shareAllOf(open, tab(["b"]), "b")).toEqual([{ id: "a" }, { id: "c" }]);
  });

  it("is offered only where it does more than Share on the tab on screen", () => {
    expect(shareAllOf(open, tab(["a", "b"]), "c")).toEqual([]);
    expect(shareAllOf(open, tab(["a", "b"]), null)).toEqual([{ id: "c" }]);
    expect(shareAllOf(open, tab(["a", "b", "c"]), null)).toEqual([]);
    expect(shareAllOf(open, tab(["a"]), "b")).toEqual([{ id: "b" }, { id: "c" }]);
  });

  it("takes no more than the backend does at once", () => {
    const rust = Object.values(import.meta.glob<string>("/src-tauri/src/ai_tabs/mod.rs", { query: "?raw", import: "default", eager: true }))[0];
    expect(rust).toContain(`static MAX_SHARE_MANY: usize = ${SHARE_ALL_MAX};`);
    const lots = Array.from({ length: SHARE_ALL_MAX + 5 }, (_, i) => ({ id: `s${i}` }));
    expect(shareAllOf(lots, tab([]), null)).toHaveLength(SHARE_ALL_MAX);
  });
});
