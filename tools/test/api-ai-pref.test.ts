import { afterEach, describe, expect, it, vi } from "vitest";
import { HIDE_API_AI_EVENT, HIDE_API_AI_KEY, readHideApiAssistant, writeHideApiAssistant } from "../../src/fork/apiAiPref";
import { extraAgentCommands } from "../../src/fork/agentSnippets";

afterEach(() => {
  delete (globalThis as any).localStorage;
  delete (globalThis as any).window;
  vi.restoreAllMocks();
});

describe("Hide built-in API assistant preference (#347)", () => {
  it("defaults to false with no storage or before being turned on", () => {
    expect(readHideApiAssistant()).toBe(false);
    const store = new Map<string, string>();
    (globalThis as any).localStorage = {
      getItem: (k: string) => store.get(k) ?? null,
      setItem: (k: string, v: string) => void store.set(k, v),
    };
    expect(readHideApiAssistant()).toBe(false);
  });

  it("persists on/off and notifies listeners on change", () => {
    const store = new Map<string, string>();
    (globalThis as any).localStorage = {
      getItem: (k: string) => store.get(k) ?? null,
      setItem: (k: string, v: string) => void store.set(k, v),
    };
    const bus = new EventTarget();
    const onVis = vi.fn();
    bus.addEventListener(HIDE_API_AI_EVENT, onVis);
    (globalThis as any).window = bus;

    writeHideApiAssistant(true);
    expect(store.get(HIDE_API_AI_KEY)).toBe("on");
    expect(readHideApiAssistant()).toBe(true);

    writeHideApiAssistant(false);
    expect(store.get(HIDE_API_AI_KEY)).toBe("off");
    expect(readHideApiAssistant()).toBe(false);
    expect(onVis).toHaveBeenCalledTimes(2);
  });
});

describe("Extra agent setup snippets (#347)", () => {
  it("builds Codex and Antigravity commands for direct and Flatpak installs", () => {
    expect(extraAgentCommands("/usr/bin/submarine", null)).toEqual({
      codex: 'codex mcp add submarine -- "/usr/bin/submarine" mcp',
      agy: 'agy mcp add submarine -- "/usr/bin/submarine" mcp',
    });
    expect(extraAgentCommands("/app/bin/submarine", "com.sinaxhpm.Submarine")).toEqual({
      codex: "codex mcp add submarine -- flatpak run com.sinaxhpm.Submarine mcp",
      agy: "agy mcp add submarine -- flatpak run com.sinaxhpm.Submarine mcp",
    });
  });
});
