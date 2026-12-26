// Settings › Sync: beside the original project's Cloud sync card (auto-sync),
// the switch for Submarine Cloud itself.
import { useEffect, useState } from "react";
import { Cloud } from "lucide-react";
import { invoke } from "@tauri-apps/api/core";
import { CARD, SettingsSection, SwitchRow } from "./parts";

// Submarine Cloud: the original project's hosted sync, sign-in and sharing.
// Kept by the backend (cloud.rs), which contacts it only while this is on;
// off by default, as profiles sync through the user's own storage instead.
function CloudSwitch() {
  const [on, setOn] = useState<boolean | null>(null);
  const [error, setError] = useState<string | null>(null);
  useEffect(() => {
    invoke<boolean>("get_cloud_enabled").then(setOn).catch(() => setOn(null));
  }, []);
  const toggle = () => {
    if (on === null) return;
    setError(null);
    invoke<boolean>("set_cloud_enabled", { enabled: !on }).then(setOn).catch((e) => setError(String(e)));
  };
  return (
    <SwitchRow
      title="Submarine Cloud"
      line="Enable Submarine's hosted cloud sync service (off by default)."
      more={
        <p>
          Connects to submarine.sinaxhpm.com for sign-in and sharing. While off, Submarine never contacts it and syncs
          through your own folder or Git repository instead (configured on the Profile tab).
        </p>
      }
      on={on === true}
      disabled={on === null}
      onToggle={toggle}
      error={error}
    />
  );
}

export function SubmarineCloudSection() {
  return (
    <SettingsSection icon={Cloud} title="Submarine Cloud">
      <div className={CARD}>
        <CloudSwitch />
      </div>
    </SettingsSection>
  );
}
