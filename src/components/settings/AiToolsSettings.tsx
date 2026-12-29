// Settings › AI tools (#32, src-tauri/src/ai_tabs): off by default, on this
// device only. On, Home's menu lists the AI tools installed (Claude Code,
// Codex, Antigravity: #117, #347) under AI tools, started already connected to
// Submarine; off, nothing listens and every AI tab's access ends. The folders
// the AI may copy files into (#159) are kept here too: added only with the
// system's folder picker, and no tool of the AI's can change them.
import { useEffect, useState } from "react";
import { Bot, FolderPlus, ShieldCheck, X } from "lucide-react";
import { invoke } from "@tauri-apps/api/core";
import { AiTrustOverview } from "../AiTrust";
import { CARD, LearnMore, SettingsSection, SwitchRow } from "./parts";
import { useHideApiAssistant, writeHideApiAssistant } from "../../fork/apiAiPref";
import { OutsideAppsCard } from "../../fork/outsideApps";

interface AiToolInfo { id: string; label: string; path: string | null }
interface AiSettings {
  enabled: boolean; flash: boolean; tools: AiToolInfo[]; pull_folders: string[]; available: boolean;
  /** This program's file, and its Flatpak id: for AI apps you start yourself (#387). */
  program?: string; flatpak?: string | null;
}

// Claude Code's own settings that keep it out of your keys: deny rules for
// its Read tool, and the sandbox's `credentials` for the commands it runs
// (code.claude.com/docs/en/permissions and /sandboxing).
const KEY_FOLDERS = ["~/.ssh", "~/.aws", "~/.config/gcloud", "~/.azure"];
const CLAUDE_KEYS_OUT = JSON.stringify({
  permissions: { deny: KEY_FOLDERS.map((f) => `Read(${f}/**)`) },
  sandbox: { enabled: true, credentials: { files: KEY_FOLDERS.map((path) => ({ path, mode: "deny" })) } },
}, null, 2);

function AiToolsCard() {
  const [info, setInfo] = useState<AiSettings | null>(null);
  const [error, setError] = useState<string | null>(null);
  const hideApiAi = useHideApiAssistant();
  useEffect(() => {
    invoke<AiSettings>("ai_settings").then(setInfo).catch((e) => setError(String(e)));
  }, []);
  const toggle = () => {
    if (!info) return;
    setError(null);
    invoke<AiSettings>("ai_set_enabled", { enabled: !info.enabled }).then(setInfo).catch((e) => setError(String(e)));
  };
  const toggleFlash = () => {
    if (!info) return;
    setError(null);
    invoke<AiSettings>("ai_set_flash", { flash: !info.flash }).then(setInfo).catch((e) => setError(String(e)));
  };
  const addFolder = () => {
    setError(null);
    invoke<AiSettings>("ai_add_pull_folder").then(setInfo).catch((e) => setError(String(e)));
  };
  const removeFolder = (path: string) => {
    setError(null);
    invoke<AiSettings>("ai_remove_pull_folder", { path }).then(setInfo).catch((e) => setError(String(e)));
  };
  if (!info) return error ? <p className="text-[11.5px] text-red-400">{error}</p> : null;
  return (
    <div className={CARD}>
      <SwitchRow
        title="AI tools"
        line="Run Claude Code, Codex, or Antigravity from Home on shared server tabs."
        more={
          <>
            <p>
              The AI never gets a key or password and never connects to a server itself: Submarine runs each command on
              its own connection after you click Allow, or automatically according to your approval rules. Closing an
              AI tab ends its access immediately.
            </p>
            <p>
              Root requests run through the server's dzdo or sudo and ask for your login password only if required. The
              AI never sees the password; a passwordless sudoers rule for allowed commands is safer.
            </p>
          </>
        }
        on={info.enabled}
        onToggle={toggle}
      />

      {info.enabled && (
        <div className="text-[12px] text-amber-200/90 leading-relaxed rounded-lg border border-amber-400/20 bg-amber-400/[0.06] px-3 py-2">
          <p>Allowed command output is sent to your AI provider.</p>
          <LearnMore>
            <p className="text-amber-200/80">
              Submarine strips recognized secrets before sending output to the AI tool and its provider (Anthropic /
              configured cloud for Claude Code, OpenAI for Codex, Google for Antigravity).
            </p>
          </LearnMore>
        </div>
      )}

      <div className="space-y-2 pt-3 border-t border-white/5">
        <div className="text-[12px] font-semibold text-zinc-500">Installed tools</div>
        <ul className="space-y-1.5 text-[12px]">
          {info.tools.map((tool) => (
            <li key={tool.id} className="flex items-start justify-between gap-2 rounded-lg border border-white/5 bg-black/20 px-2.5 py-1.5">
              <div className="min-w-0">
                <div className="text-zinc-200 font-medium">{tool.label}</div>
                {tool.path && (
                  <div className="font-mono text-[11px] text-zinc-500 break-all select-text">{tool.path}</div>
                )}
              </div>
              <span
                className={`shrink-0 px-1.5 py-0.5 rounded text-[10px] font-semibold ${
                  tool.path ? "bg-emerald-500/10 text-emerald-300 border border-emerald-500/20" : "bg-white/5 text-zinc-500"
                }`}
              >
                {tool.path ? "Installed" : "Not found"}
              </span>
            </li>
          ))}
        </ul>
        <p className="text-[11.5px] text-zinc-500 leading-relaxed">
          {info.tools.some((tool) => tool.path)
            ? (info.enabled ? "Start from Home → arrow beside + → AI tools." : "Turn AI tools on to launch them from Home.")
            : "Install a supported CLI, then reopen Settings."}
        </p>
        <LearnMore label="Privacy & permissions">
          <p>
            Claude Code and Codex launch pre-configured for Submarine's MCP bridge so Submarine handles approvals
            directly. In Antigravity, allow <span className="font-mono">mcp(submarine-ssh-bridge/*)</span> in{" "}
            <span className="font-mono">/permissions</span> to skip the extra CLI prompt.
          </p>
          <p>
            Common secrets (private keys, tokens, hashes, URL passwords) are masked as [hidden by Submarine]. Every
            request and decision is recorded locally in ai-audit.log (Help › Troubleshooting).
          </p>
          <p>
            AI tools start in an isolated workspace without SSH_AUTH_SOCK or cloud CLI credentials in their
            environment, though they still run under your user account (so IdentityAgent, ControlMaster sockets, or
            unencrypted keys may remain reachable).
          </p>
          <p>
            To keep Claude Code out of credential folders on macOS, Linux, or WSL2, add this to ~/.claude/settings.json
            (on Windows, run Submarine and AI tools in WSL2 or a VM for production access):
          </p>
          <pre className="whitespace-pre-wrap break-all rounded-lg bg-black/40 border border-white/5 p-2 font-mono text-[10.5px] text-zinc-400 select-text">{CLAUDE_KEYS_OUT}</pre>
        </LearnMore>
      </div>

      {info.enabled && info.available && <OutsideAppsCard program={info.program ?? ""} flatpak={info.flatpak ?? null} />}

      <div className="pt-3 border-t border-white/5 space-y-3">
        <SwitchRow
          small
          title="Flash the taskbar when the AI needs you"
          line="Flash Submarine's taskbar button when an AI command waits for approval."
          on={info.flash}
          onToggle={toggleFlash}
        />
        <SwitchRow
          small
          title="Hide built-in API assistant"
          line="Hide the built-in API assistant from the sidebar, server tabs, and Settings."
          on={hideApiAi}
          onToggle={() => writeHideApiAssistant(!hideApiAi)}
        />
      </div>

      {info.available && (
        <div className="pt-3 border-t border-white/5 space-y-2">
          <div className="text-sm font-semibold text-zinc-100">Folders the AI may copy into</div>
          <p className="text-[12px] text-zinc-400 leading-relaxed">
            Local folders where AI tools may save files downloaded from servers.
          </p>
          <LearnMore>
            <p>
              Each server's downloads go into a subfolder and never overwrite existing files. Nothing can be copied to
              this computer until you add at least one folder. Kept locally; the AI cannot edit this list.
            </p>
          </LearnMore>
          {info.pull_folders.length > 0 && (
            <ul className="space-y-1">
              {info.pull_folders.map((f) => (
                <li key={f} className="flex items-center gap-2 rounded-lg border border-white/5 bg-black/20 px-2 py-1">
                  <span className="flex-1 font-mono text-[11.5px] text-zinc-300 break-all select-text">{f}</span>
                  <button
                    type="button"
                    onClick={() => removeFolder(f)}
                    title="Remove this folder"
                    aria-label={`Remove ${f}`}
                    className="shrink-0 p-1 rounded text-zinc-500 hover:text-red-300 hover:bg-white/5"
                  >
                    <X size={13} />
                  </button>
                </li>
              ))}
            </ul>
          )}
          <button
            type="button"
            onClick={addFolder}
            className="h-8 px-3 rounded-lg border border-white/10 bg-white/[0.03] text-[12px] text-zinc-200 hover:border-primary/40 hover:text-white flex items-center gap-1.5"
          >
            <FolderPlus size={13} /> Add a folder…
          </button>
        </div>
      )}
      {error && <p className="text-[11.5px] text-red-400">{error}</p>}
    </div>
  );
}

export function AiToolsSection() {
  return (
    <>
      <SettingsSection icon={Bot} title="Local AI tools">
        <AiToolsCard />
      </SettingsSection>
      <SettingsSection icon={ShieldCheck} title="AI command approvals">
        <div className={CARD}>
          <div>
            <p className="text-[12.5px] text-zinc-400 leading-relaxed">
              Default approval level and command rules for local AI tools (kept on this device only).
            </p>
            <LearnMore>
              <p>
                Not synced and cannot be changed by a shared profile or the AI. Every command still appears in the AI
                panel and audit log, and Stop ends it immediately.
              </p>
            </LearnMore>
          </div>
          <AiTrustOverview />
        </div>
      </SettingsSection>
    </>
  );
}
