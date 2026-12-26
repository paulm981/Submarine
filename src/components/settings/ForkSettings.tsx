// The fork's own cards, under the tab each belongs to. The original
// project's cards stay in SettingsPanel.tsx, sorted by `InTab`; these come
// after them, in this order. When a Settings search query is active, all
// available fork sections render so the search matches across every tab.
import { IS_MOBILE } from "../../util/platform";
import type { SettingsTab } from "./categories";
import { AiToolsSection } from "./AiToolsSettings";
import { LiveEditSection } from "./GeneralSettings";
import { LicensesSection, TroubleshootingSection, ForkReleasesSection } from "./HelpSettings";
import { JumpHostsSection, ServersSection, SessionsSection } from "./ServersSettings";
import { SubmarineCloudSection } from "./SyncSettings";
import { HomeTerminalSection } from "./TerminalSettings";
import { useSettingsQuery } from "./search";

export function ForkSettings({ tab, settings, setSettings }: { tab: SettingsTab; settings: any; setSettings: any }) {
  const searching = useSettingsQuery().trim().length > 0;
  if (searching) {
    return (
      <>
        {!IS_MOBILE && <LiveEditSection />}
        {!IS_MOBILE && <HomeTerminalSection />}
        <ServersSection settings={settings} setSettings={setSettings} />
        <JumpHostsSection />
        <SessionsSection />
        {!IS_MOBILE && <AiToolsSection />}
        <SubmarineCloudSection />
        <ForkReleasesSection settings={settings} setSettings={setSettings} />
        <TroubleshootingSection />
        <LicensesSection />
      </>
    );
  }
  switch (tab) {
    case "general":
      // Not on a phone or tablet, which has no editor to open files in.
      return IS_MOBILE ? null : <LiveEditSection />;
    case "terminal":
      return IS_MOBILE ? null : <HomeTerminalSection />;
    case "servers":
      return (
        <>
          <ServersSection settings={settings} setSettings={setSettings} />
          <JumpHostsSection />
          <SessionsSection />
        </>
      );
    case "ai":
      return IS_MOBILE ? null : <AiToolsSection />;
    case "sync":
      return <SubmarineCloudSection />;
    case "help":
      return (
        <>
          <ForkReleasesSection settings={settings} setSettings={setSettings} />
          <TroubleshootingSection />
          <LicensesSection />
        </>
      );
  }
}
