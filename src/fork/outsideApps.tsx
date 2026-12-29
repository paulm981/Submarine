// Settings › AI tools › "AI apps you start yourself" (#387): the line to add
// to Claude Desktop, Claude Code, the Codex app or CLI, Antigravity, or any
// other app (T3 Code), so it uses Submarine as its SSH bridge the way an AI
// tool started from Home's menu does. Each runs `submarine --mcp --connect
// "<name>"` under the server name Home's launches use (`submarine-ssh-bridge`),
// so inside a tool started from Home the entry is that tab's, not a second
// one. The app connecting waits for your OK in the AI panel (ai_tabs, mod.rs).
import { useState } from "react";
import { Check, Copy } from "lucide-react";
import { copyText } from "../util/clipboard";
import { IS_MAC, IS_WINDOWS } from "../util/platform";

/** The MCP server's name: the one Home's launches use (tools::SERVER). */
export const BRIDGE = "submarine-ssh-bridge";

/** The program and its arguments for an app called `name`: this program
 *  with `--mcp --connect`, or under Flatpak `flatpak run <id>` first. */
export const bridgeCommand = (program: string, flatpak: string | null, name: string): { command: string; args: string[] } =>
  flatpak
    ? { command: "flatpak", args: ["run", flatpak, "--mcp", "--connect", name] }
    : { command: program, args: ["--mcp", "--connect", name] };

/** A word for a shell line: quoted when it has a space or a quote. */
const word = (w: string) => (/^[A-Za-z0-9_./:@=-]+$/.test(w) ? w : `"${w.replace(/"/g, '\\"')}"`);

/** Each app's line (#387). */
export const outsideAppLines = (program: string, flatpak: string | null) => {
  const line = (name: string) => {
    const c = bridgeCommand(program, flatpak, name);
    return [c.command, ...c.args].map(word).join(" ");
  };
  const desktop = bridgeCommand(program, flatpak, "Claude Desktop");
  return {
    claudeDesktop: JSON.stringify({ mcpServers: { [BRIDGE]: desktop } }, null, 2),
    claudeCode: `claude mcp add --scope user ${BRIDGE} -- ${line("Claude Code")}`,
    codex: `codex mcp add ${BRIDGE} -- ${line("Codex")}`,
    agy: `agy mcp add ${BRIDGE} -- ${line("Antigravity")}`,
    other: bridgeCommand(program, flatpak, "T3 Code"),
  };
};

/** Where Claude Desktop keeps its MCP servers, on this system. */
const claudeDesktopFile = IS_WINDOWS
  ? "%APPDATA%\\Claude\\claude_desktop_config.json"
  : IS_MAC
    ? "~/Library/Application Support/Claude/claude_desktop_config.json"
    : "claude_desktop_config.json";

export function OutsideAppsCard({ program, flatpak }: { program: string; flatpak: string | null }) {
  const [copied, setCopied] = useState<string | null>(null);
  if (!program && !flatpak) return null;
  const lines = outsideAppLines(program, flatpak);
  const copy = (what: string, text: string) => {
    void copyText(text).then(() => {
      setCopied(what);
      setTimeout(() => setCopied((c) => (c === what ? null : c)), 1500);
    });
  };
  const otherArgs = lines.other.args.map(word).join(" ");
  return (
    <div className="space-y-3 pt-3 border-t border-white/5" role="group" aria-label="AI apps you start yourself">
      <div>
        <div className="text-[12px] font-semibold text-zinc-500">AI apps you start yourself</div>
        <p className="text-[11.5px] text-zinc-500 leading-relaxed mt-1">
          Claude Desktop, the Codex app, Antigravity, T3 Code and other apps can use Submarine as their SSH bridge too. Add
          the line for the app, restart it, and while Submarine is open with AI tools on, it shows up in the AI panel for you
          to allow. Then it's an AI tab like one from Home: share servers with it, and each command waits for your Allow. It
          never gets a key or a password.
        </p>
      </div>
      <Row label={`Claude Desktop: add to ${claudeDesktopFile}`} text={lines.claudeDesktop} copied={copied === "desktop"} onCopy={() => copy("desktop", lines.claudeDesktop)} />
      <Row label="Claude Code" text={lines.claudeCode} copied={copied === "claude"} onCopy={() => copy("claude", lines.claudeCode)} />
      <Row label="Codex (the app and the CLI share it)" text={lines.codex} copied={copied === "codex"} onCopy={() => copy("codex", lines.codex)} />
      <Row label="Antigravity" text={lines.agy} copied={copied === "agy"} onCopy={() => copy("agy", lines.agy)} />
      <Row
        label={`Any other app, such as T3 Code: a stdio MCP server named ${BRIDGE}, with this command and these arguments`}
        text={`${lines.other.command}\n${otherArgs}`}
        copied={copied === "other"}
        onCopy={() => copy("other", `${word(lines.other.command)} ${otherArgs}`)}
      />
      <p className="text-[11px] text-zinc-500 leading-relaxed">
        The name after <span className="font-mono">--connect</span> is what the AI panel calls it: change it as you like.
        Keep the server named <span className="font-mono">{BRIDGE}</span>, so that a tool started from Home's menu uses its
        own entry instead.
      </p>
    </div>
  );
}

function Row({ label, text, copied, onCopy }: { label: string; text: string; copied: boolean; onCopy: () => void }) {
  return (
    <div>
      <div className="text-[11px] text-zinc-500 mb-1">{label}</div>
      <div className="flex items-start gap-2">
        <pre className="flex-1 min-w-0 overflow-x-auto bg-zinc-950 border border-white/10 rounded-lg p-2 text-[11px] text-zinc-300 whitespace-pre select-text">{text}</pre>
        <button
          type="button"
          aria-label={`Copy (${label})`}
          onClick={onCopy}
          className="h-8 w-8 shrink-0 rounded-lg border border-white/10 text-zinc-400 hover:text-zinc-100 hover:bg-white/5 flex items-center justify-center"
        >
          {copied ? <Check size={13} /> : <Copy size={13} />}
        </button>
      </div>
    </div>
  );
}
