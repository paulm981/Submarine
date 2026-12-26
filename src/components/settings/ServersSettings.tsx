// Settings › Servers & sessions: how servers show and close, jump hosts (how
// many logins, and whether tabs share them), and sessions kept between
// connections.
import { useEffect, useState } from "react";
import { History, Network, Server } from "lucide-react";
import { invoke } from "@tauri-apps/api/core";
import { KeepSessionSetting } from "../KeptSessions";
import { CARD, LearnMore, SettingsSection, SwitchRow } from "./parts";

// The "Jump hosts" card: one number and one switch. The number is
// "Logins per jump host" (multiexec.rs, jump_login_limit.json): with sharing
// off, how many tabs log in to a jump host at once; with sharing on, also how
// many logins one jump host keeps open for the tabs that share them
// (jump_pool.rs, #237). The switch is jump_share.json, off unless turned on.
// Both are kept by the backend, which does the queueing and the sharing.
function JumpLoginLimit() {
  const [limit, setLimit] = useState<number | null>(null);
  const [draft, setDraft] = useState("");
  const [error, setError] = useState<string | null>(null);
  useEffect(() => {
    invoke<number>("get_jump_login_limit").then((n) => { setLimit(n); setDraft(String(n)); }).catch(() => setLimit(null));
  }, []);
  const save = () => {
    const n = Number(draft.trim());
    if (!Number.isInteger(n) || n < 0 || n > 256) {
      setError("A whole number from 0 to 256.");
      return;
    }
    setError(null);
    invoke<number>("set_jump_login_limit", { limit: n })
      .then((v) => { setLimit(v); setDraft(String(v)); })
      .catch((e) => setError(String(e)));
  };
  return (
    <div className="flex items-start justify-between gap-4">
      <div className="min-w-0">
        <div className="text-sm font-semibold text-zinc-100">Logins per jump host</div>
        <p className="text-[12px] text-zinc-400 leading-relaxed mt-1">
          Max simultaneous logins to one jump host (0 = unlimited).
        </p>
        <LearnMore>
          <p>
            With sharing off, limits how many tabs authenticate to the jump host at once (OpenSSH defaults to 10).
            With sharing on, limits how many shared connections stay open (a new one opens once existing logins each
            carry two tabs; 0 opens one per two tabs).
          </p>
          <p className="mt-2">
            Each jump host in a ProxyJump chain from ~/.ssh/config is counted individually. Direct connections are not
            limited.
          </p>
        </LearnMore>
        {error && <p className="text-[11px] text-red-400 mt-1">{error}</p>}
      </div>
      <input
        type="number"
        min={0}
        max={256}
        aria-label="Logins per jump host"
        value={draft}
        disabled={limit === null}
        onChange={(e) => setDraft(e.target.value)}
        onBlur={save}
        onKeyDown={(e) => { if (e.key === "Enter") save(); }}
        className="shrink-0 w-20 h-9 px-2 bg-zinc-900/60 border border-white/10 rounded-lg text-[13px] text-zinc-50 text-center outline-none focus:border-primary/50"
      />
    </div>
  );
}

function JumpSharing() {
  const [on, setOn] = useState<boolean | null>(null);
  const [error, setError] = useState<string | null>(null);
  useEffect(() => {
    invoke<boolean>("get_jump_sharing").then(setOn).catch(() => setOn(null));
  }, []);
  const toggle = () => {
    if (on === null) return;
    invoke<boolean>("set_jump_sharing", { on: !on })
      .then((v) => { setOn(v); setError(null); })
      .catch((e) => setError(String(e)));
  };
  return (
    <SwitchRow
      title="Share logins between tabs"
      line="Reuse one jump-host login across SSH tabs behind the same jump host."
      more={
        <>
          <p>
            MFA codes and push approvals are prompted once per shared login rather than once per tab, up to the limit
            above. Typed passwords are reused for additional logins; one-time codes are not.
          </p>
          <p className="mt-2">
            Heavy terminal output can be slightly slower on a shared login. SFTP, port forwards, RDP, VNC, telnet, FTP,
            and Monitoring keep their own connections. Shared logins stay open 30 seconds after the last tab closes.
          </p>
        </>
      }
      on={on === true}
      disabled={on === null}
      onToggle={toggle}
      error={error}
    />
  );
}

const mono = "font-mono text-zinc-300";

export function ServersSection({ settings, setSettings }: any) {
  return (
    <SettingsSection icon={Server} title="Servers">
      <div className={CARD}>
        <SwitchRow
          title="Show each server's OS"
          line="Show an OS badge beside each server name."
          more={
            <p>
              Reads <span className={mono}>/etc/os-release</span> (or <span className={mono}>uname</span> /{" "}
              <span className={mono}>ver</span>) on first connect. Turn off on servers with strict command auditing or
              forced-command keys.
            </p>
          }
          on={settings.detectOs !== false}
          onToggle={() => setSettings((s: any) => ({ ...s, detectOs: !(s.detectOs !== false) }))}
        />
        <SwitchRow
          title="Ask before closing a connected session"
          line="Confirm before closing an active SSH tab."
          more="Closing multiple tabs at once or quitting with open sessions still asks."
          on={settings.confirmCloseSession !== false}
          onToggle={() => setSettings((s: any) => ({ ...s, confirmCloseSession: !(s.confirmCloseSession !== false) }))}
        />
        <SwitchRow
          title="Play a sound when a pinged server answers again"
          line="Play a quiet chime when a pinged server comes back online."
          more="Start pinging a server by right-clicking it and choosing Ping."
          on={settings.pingSound !== false}
          onToggle={() => setSettings((s: any) => ({ ...s, pingSound: !(s.pingSound !== false) }))}
        />
      </div>
    </SettingsSection>
  );
}

export function JumpHostsSection() {
  return (
    <SettingsSection icon={Network} title="Jump hosts">
      <div className={CARD}>
        <JumpLoginLimit />
        <JumpSharing />
      </div>
    </SettingsSection>
  );
}

export function SessionsSection() {
  return (
    <SettingsSection icon={History} title="Sessions">
      <KeepSessionSetting />
    </SettingsSection>
  );
}
