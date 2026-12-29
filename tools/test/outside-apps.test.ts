// AI apps you start yourself (#387): the line each app is given.

import { describe, expect, it } from "vitest";

const { BRIDGE, bridgeCommand, outsideAppLines } = await import("../../src/fork/outsideApps");

describe("the line an AI app you start yourself is given", () => {
  it("runs this program with --mcp --connect and its name, under Home's server name", () => {
    expect(BRIDGE).toBe("submarine-ssh-bridge");
    expect(bridgeCommand("/usr/bin/submarine", null, "T3 Code")).toEqual({ command: "/usr/bin/submarine", args: ["--mcp", "--connect", "T3 Code"] });
    const l = outsideAppLines("/usr/bin/submarine", null);
    expect(l.claudeCode).toBe('claude mcp add --scope user submarine-ssh-bridge -- /usr/bin/submarine --mcp --connect "Claude Code"');
    expect(l.codex).toBe("codex mcp add submarine-ssh-bridge -- /usr/bin/submarine --mcp --connect Codex");
    expect(l.agy).toBe("agy mcp add submarine-ssh-bridge -- /usr/bin/submarine --mcp --connect Antigravity");
    expect(JSON.parse(l.claudeDesktop)).toEqual({ mcpServers: { "submarine-ssh-bridge": { command: "/usr/bin/submarine", args: ["--mcp", "--connect", "Claude Desktop"] } } });
  });

  it("quotes a Windows path with spaces, and keeps its backslashes in JSON", () => {
    const exe = "C:\\Program Files\\Submarine\\submarine.exe";
    const l = outsideAppLines(exe, null);
    expect(l.codex).toBe(`codex mcp add submarine-ssh-bridge -- "${exe}" --mcp --connect Codex`);
    expect(JSON.parse(l.claudeDesktop).mcpServers["submarine-ssh-bridge"].command).toBe(exe);
  });

  it("under Flatpak, starts it with flatpak run", () => {
    const l = outsideAppLines("/app/bin/submarine", "com.sinaxhpm.Submarine");
    expect(l.codex).toBe("codex mcp add submarine-ssh-bridge -- flatpak run com.sinaxhpm.Submarine --mcp --connect Codex");
    expect(l.other).toEqual({ command: "flatpak", args: ["run", "com.sinaxhpm.Submarine", "--mcp", "--connect", "T3 Code"] });
  });
});

describe("the AI panel's card for an app you started yourself", () => {
  const panel = Object.values(import.meta.glob<string>("/src/components/AiPanel.tsx", { query: "?raw", import: "default", eager: true }))[0];

  it("says the name is the program's own claim, and answers with ai_connect_answer", () => {
    expect(panel).toContain("A program calling itself");
    expect(panel).toContain('act("ai_connect_answer", { tabId: a.tab_id, allow, remember })');
    // Its buttons take the deliberate click a request's do.
    const card = panel.slice(panel.indexOf("export const ConnectAskCard"), panel.indexOf("export const ServerAskCard"));
    expect(card.match(/onDown=\{down\} accept=\{accept\}/g)).toHaveLength(3);
  });
});
