// Per-device preference to hide upstream's built-in API-key AI assistant
// UI (the AI sidebar button, each server's AI tool tab, and Settings -> AI
// tools -> AI Assistant) without deleting upstream code (#347).
import { useEffect, useState } from "react";

export const HIDE_API_AI_KEY = "submarine-hide-api-assistant";
export const HIDE_API_AI_EVENT = "submarine-api-ai-vis";

export function readHideApiAssistant(): boolean {
  try {
    return localStorage.getItem(HIDE_API_AI_KEY) === "on";
  } catch {
    return false;
  }
}

export function writeHideApiAssistant(hide: boolean): void {
  try {
    localStorage.setItem(HIDE_API_AI_KEY, hide ? "on" : "off");
  } catch {
    /* keep in-memory state if storage refuses */
  }
  if (typeof window !== "undefined") {
    window.dispatchEvent(new Event(HIDE_API_AI_EVENT));
  }
}

export function useHideApiAssistant(): boolean {
  const [hidden, setHidden] = useState<boolean>(readHideApiAssistant);
  useEffect(() => {
    const sync = () => setHidden(readHideApiAssistant());
    const onStorage = (e: StorageEvent) => {
      if (e.key === null || e.key === HIDE_API_AI_KEY) sync();
    };
    window.addEventListener(HIDE_API_AI_EVENT, sync);
    window.addEventListener("storage", onStorage);
    return () => {
      window.removeEventListener(HIDE_API_AI_EVENT, sync);
      window.removeEventListener("storage", onStorage);
    };
  }, []);
  return hidden;
}

/** Leaves the upstream AI page when the user hides the built-in API assistant. */
export function useHideAiRailView(hide: boolean, activeView: string, setActiveView: (v: string) => void): void {
  useEffect(() => {
    if (hide && activeView === "ai") setActiveView("nodes");
  }, [hide, activeView, setActiveView]);
}
