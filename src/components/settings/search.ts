// Settings search store & pure matching helper (#385). Kept outside React so
// SettingsTabBar and InTab share the filter without adding props to the
// original project's SettingsPanel.tsx.
import { useSyncExternalStore } from "react";

let query = "";
const listeners = new Set<() => void>();

export function getSettingsQuery(): string {
  return query;
}

export function setSettingsQuery(next: string): void {
  if (next === query) return;
  query = next;
  for (const fn of listeners) fn();
}

export function subscribeSettingsQuery(fn: () => void): () => void {
  listeners.add(fn);
  return () => { listeners.delete(fn); };
}

export function useSettingsQuery(): string {
  return useSyncExternalStore(subscribeSettingsQuery, getSettingsQuery, getSettingsQuery);
}

/** Splits a user query into normalized lowercase terms. */
export function queryTerms(raw: string): string[] {
  return raw.trim().toLowerCase().split(/\s+/).filter(Boolean);
}

/** True when `text` contains every whitespace-separated term in `raw` (case-insensitive). */
export function matchesSettingsQuery(text: string, raw: string): boolean {
  const terms = queryTerms(raw);
  if (terms.length === 0) return true;
  const hay = text.toLowerCase();
  return terms.every((term) => hay.includes(term));
}
