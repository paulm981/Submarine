// Extra setup snippets shown in Settings -> AI agents alongside upstream's
// Claude Code command, so Codex and Antigravity (agy) are one click to copy (#347).
import { Check, Copy } from "lucide-react";

export function extraAgentCommands(program: string, flatpak: string | null) {
  return flatpak
    ? {
        codex: `codex mcp add submarine -- flatpak run ${flatpak} mcp`,
        agy: `agy mcp add submarine -- flatpak run ${flatpak} mcp`,
      }
    : {
        codex: `codex mcp add submarine -- "${program}" mcp`,
        agy: `agy mcp add submarine -- "${program}" mcp`,
      };
}

export function ExtraAgentSnippets({
  program,
  flatpak,
  copied,
  onCopy,
}: {
  program: string;
  flatpak: string | null;
  copied: string | null;
  onCopy: (what: string, text: string) => void;
}) {
  const cmds = extraAgentCommands(program, flatpak);
  return (
    <>
      <SnippetRow label="Codex CLI" text={cmds.codex} copied={copied === "codex"} onCopy={() => onCopy("codex", cmds.codex)} />
      <SnippetRow label="Antigravity CLI (agy)" text={cmds.agy} copied={copied === "agy"} onCopy={() => onCopy("agy", cmds.agy)} />
    </>
  );
}

function SnippetRow({ label, text, copied, onCopy }: { label: string; text: string; copied: boolean; onCopy: () => void }) {
  return (
    <div>
      <div className="text-[11px] text-zinc-500 mb-1">{label}</div>
      <div className="flex items-start gap-2">
        <pre className="flex-1 min-w-0 overflow-x-auto bg-zinc-950 border border-white/10 rounded-lg p-2 text-[11px] text-zinc-300 whitespace-pre">{text}</pre>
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
