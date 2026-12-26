// The tabs across the top of Settings (#168), search across all tabs (#385),
// and what shows under the one that's open: the original project's cards by
// their heading, then the fork's own (ForkSettings).
import {
  Children, isValidElement, useCallback, useEffect, useLayoutEffect, useRef, useState,
  type KeyboardEvent, type MouseEvent, type ReactNode,
} from "react";
import { Bot, Cloud, LifeBuoy, Palette, Search, Server, TerminalSquare, X, type LucideIcon } from "lucide-react";
import { IS_MOBILE } from "../../util/platform";
import {
  SETTINGS_TABS, availableTabs, headingOf, readTab, tabForAiSettings, tabForHeading, writeTab, type SettingsTab,
} from "./categories";
import { ForkSettings } from "./ForkSettings";
import { AiSettings } from "../ai/AiSettings";
import { AgentSettings } from "../agents/AgentSettings";
import { ShortcutSettings } from "../ShortcutSettings";
import { t } from "../../i18n";
import { useHideApiAssistant } from "../../fork/apiAiPref";
import { matchesSettingsQuery, setSettingsQuery, useSettingsQuery } from "./search";
import "./settings.css";

const ICONS: Record<SettingsTab, LucideIcon> = {
  general: Palette,
  terminal: TerminalSquare,
  servers: Server,
  ai: Bot,
  sync: Cloud,
  help: LifeBuoy,
};

const PANEL_ID = "settings-panel";
const tabId = (tab: SettingsTab) => `settings-tab-${tab}`;

/** The open tab, remembered on this device. */
export function useSettingsTab(): [SettingsTab, (tab: SettingsTab) => void] {
  const [tab, setTab] = useState<SettingsTab>(() => readTab(availableTabs(IS_MOBILE)));
  const choose = useCallback((next: SettingsTab) => {
    setTab(next);
    writeTab(next);
  }, []);
  return [tab, choose];
}

export function SettingsTabBar({ tab, onChange }: { tab: SettingsTab; onChange: (tab: SettingsTab) => void }) {
  const ids = availableTabs(IS_MOBILE);
  const tabs = SETTINGS_TABS.filter((entry) => ids.includes(entry.id));
  const buttons = useRef(new Map<SettingsTab, HTMLButtonElement>());
  const query = useSettingsQuery();
  const searching = query.trim().length > 0;

  useEffect(() => () => setSettingsQuery(""), []);

  const pick = (next: SettingsTab) => {
    if (query) setSettingsQuery("");
    onChange(next);
  };

  // Arrow keys, Home and End move along the tabs, and open the one they reach.
  const onKeyDown = (e: KeyboardEvent<HTMLDivElement>) => {
    const at = ids.indexOf(tab);
    const to =
      e.key === "ArrowRight" || e.key === "ArrowDown" ? (at + 1) % ids.length
      : e.key === "ArrowLeft" || e.key === "ArrowUp" ? (at - 1 + ids.length) % ids.length
      : e.key === "Home" ? 0
      : e.key === "End" ? ids.length - 1
      : -1;
    if (to < 0) return;
    e.preventDefault();
    pick(ids[to]);
    buttons.current.get(ids[to])?.focus();
  };

  return (
    <div className="flex flex-wrap items-center justify-between gap-3 mb-6 sm:mb-8">
      <div role="tablist" aria-label="Settings" onKeyDown={onKeyDown} className="flex flex-wrap gap-2">
        {tabs.map(({ id, label }) => {
          const Icon = ICONS[id];
          const on = !searching && id === tab;
          return (
            <button
              key={id}
              ref={(el) => { if (el) buttons.current.set(id, el); else buttons.current.delete(id); }}
              type="button"
              role="tab"
              id={tabId(id)}
              aria-selected={on}
              aria-controls={PANEL_ID}
              tabIndex={on || (searching && id === tab) ? 0 : -1}
              onClick={() => pick(id)}
              className={`inline-flex items-center gap-2 px-3.5 h-9 rounded-xl border text-xs font-bold uppercase tracking-wider whitespace-nowrap transition-all outline-none focus-visible:ring-2 focus-visible:ring-primary/50 ${
                on ? "bg-primary/10 border-primary/30 text-primary" : "bg-zinc-900 border-white/5 text-zinc-400 hover:bg-white/5 hover:text-zinc-200"
              }`}
            >
              <Icon size={14} /> {label}
            </button>
          );
        })}
      </div>
      <div className="relative w-full sm:w-56">
        <Search size={13} aria-hidden="true" className="pointer-events-none absolute left-3 top-1/2 -translate-y-1/2 text-zinc-500" />
        <input
          type="text"
          role="searchbox"
          value={query}
          onChange={(e) => setSettingsQuery(e.target.value)}
          onKeyDown={(e) => {
            if (e.key === "Escape" && query) {
              e.preventDefault();
              setSettingsQuery("");
            }
          }}
          placeholder="Search settings…"
          aria-label="Search settings"
          className="w-full h-9 pl-8 pr-8 rounded-xl bg-zinc-900 border border-white/10 text-xs text-zinc-200 placeholder:text-zinc-500 outline-none focus:border-primary/50"
        />
        {query && (
          <button
            type="button"
            onClick={() => setSettingsQuery("")}
            aria-label="Clear search"
            className="absolute right-2 top-1/2 -translate-y-1/2 p-1 rounded text-zinc-500 hover:text-white"
          >
            <X size={12} />
          </button>
        )}
      </div>
    </div>
  );
}

/** The original project's AI settings, components of their own rather than
 *  cards in SettingsPanel (categories.ts, tabForAiSettings). */
const AI_SETTINGS: readonly unknown[] = [AiSettings, AgentSettings];

/** The tab a card in SettingsPanel goes under. */
const tabOf = (card: ReactNode): SettingsTab => {
  if (isValidElement(card)) {
    if (AI_SETTINGS.includes(card.type)) return tabForAiSettings(availableTabs(IS_MOBILE));
    if (card.type === ShortcutSettings) return "general";
  }
  return tabForHeading(headingOf(card), t);
};

// Status/warning paragraphs stay fully visible and never fold.
const STATUS_CLASS = /\btext-(?:red|rose|amber|emerald)-/;

function clearCompact(p: HTMLElement) {
  delete p.dataset.compactP;
  p.removeAttribute("tabindex");
  p.removeAttribute("role");
  p.removeAttribute("aria-expanded");
  p.removeAttribute("title");
}

function setCompactState(p: HTMLElement, state: "collapsed" | "expanded") {
  p.dataset.compactP = state;
  p.tabIndex = 0;
  p.setAttribute("role", "button");
  p.setAttribute("aria-expanded", state === "expanded" ? "true" : "false");
  p.title = state === "expanded" ? "Click to collapse" : "Click to read full description";
}

/** Folds long (>2 line) description paragraphs in upstream cards without
 *  mutating React's DOM tree or touching upstream SettingsPanel.tsx copy. */
function syncCompactParagraphs(root: HTMLElement, expanded: WeakSet<HTMLElement>) {
  const candidates = root.querySelectorAll<HTMLElement>(".bg-shade-121215 p");
  for (const p of candidates) {
    if (
      p.closest("[data-fork-section], [data-compact-ignore], table, button, label, [hidden]") ||
      p.matches('[role="alert"]') ||
      STATUS_CLASS.test(p.className) ||
      p.querySelector("a, button, input, select") ||
      p.offsetParent === null
    ) {
      if (p.dataset.compactP) clearCompact(p);
      continue;
    }
    const text = (p.textContent ?? "").trim();
    if (text.length < 95) {
      if (p.dataset.compactP) clearCompact(p);
      continue;
    }
    if (expanded.has(p)) {
      setCompactState(p, "expanded");
      continue;
    }
    p.dataset.compactP = "collapsed";
    if (p.scrollHeight > p.clientHeight + 2) {
      setCompactState(p, "collapsed");
    } else {
      clearCompact(p);
    }
  }
}

/** Shows only sections and cards matching `query`, using data-settings-hidden
 *  so React's tree stays intact. Returns the number of visible sections. */
function applySearchFilter(root: HTMLElement, query: string): number {
  const searching = query.trim().length > 0;
  for (const hidden of root.querySelectorAll<HTMLElement>("[data-settings-hidden]")) {
    delete hidden.dataset.settingsHidden;
  }
  if (!searching) return -1;

  let visibleSections = 0;
  for (const child of Array.from(root.children)) {
    if (!(child instanceof HTMLElement) || child.tagName !== "SECTION") continue;
    const kids = Array.from(child.children).filter((el): el is HTMLElement => el instanceof HTMLElement);
    const cards = kids.filter((el) => el.classList.contains("bg-shade-121215"));
    const heading = kids[0] && !kids[0].classList.contains("bg-shade-121215") ? kids[0] : null;
    const headingMatches = heading ? matchesSettingsQuery(heading.textContent ?? "", query) : false;

    if (cards.length >= 2 && !headingMatches) {
      let matchedCards = 0;
      for (const el of kids) {
        if (el === heading) continue;
        const ok = matchesSettingsQuery(el.textContent ?? "", query);
        if (ok) {
          if (el.classList.contains("bg-shade-121215")) matchedCards++;
        } else {
          el.dataset.settingsHidden = "true";
        }
      }
      if (matchedCards === 0) {
        child.dataset.settingsHidden = "true";
      } else {
        visibleSections++;
      }
    } else if (matchesSettingsQuery(child.textContent ?? "", query)) {
      visibleSections++;
    } else {
      child.dataset.settingsHidden = "true";
    }
  }
  return visibleSections;
}

/** Around the original project's cards: only those under the open tab show
 *  (a card with a heading the fork doesn't know shows under General), and
 *  ForkSettings, which picks its own. A `contents` box, so the cards stay in
 *  the page's columns. */
export function InTab({ tab, children }: { tab: SettingsTab; children: ReactNode }) {
  const hideApiAi = useHideApiAssistant();
  const query = useSettingsQuery();
  const searching = query.trim().length > 0;
  const panelRef = useRef<HTMLDivElement | null>(null);
  const expandedRef = useRef<WeakSet<HTMLElement>>(new WeakSet());
  const [noMatches, setNoMatches] = useState(false);

  const shown = Children.toArray(children).filter(
    (card) =>
      !(hideApiAi && isValidElement(card) && card.type === AiSettings) &&
      (searching || (isValidElement(card) && card.type === ForkSettings) || tabOf(card) === tab),
  );

  const queryRef = useRef(query);
  queryRef.current = query;

  useLayoutEffect(() => {
    const el = panelRef.current;
    if (!el) return;
    const visible = applySearchFilter(el, query);
    setNoMatches(searching && visible === 0);
    syncCompactParagraphs(el, expandedRef.current);
  }, [tab, query, searching, hideApiAi]);

  useEffect(() => {
    const el = panelRef.current;
    const box = el?.parentElement;
    if (!el || !box) return;
    let raf = 0;
    const refresh = () => {
      cancelAnimationFrame(raf);
      raf = requestAnimationFrame(() => {
        const node = panelRef.current;
        if (!node) return;
        const q = queryRef.current;
        const visible = applySearchFilter(node, q);
        setNoMatches(q.trim().length > 0 && visible === 0);
        syncCompactParagraphs(node, expandedRef.current);
      });
    };
    const ro = typeof ResizeObserver !== "undefined" ? new ResizeObserver(refresh) : null;
    ro?.observe(box);
    const mo = typeof MutationObserver !== "undefined" ? new MutationObserver(refresh) : null;
    mo?.observe(el, { childList: true, subtree: true });
    return () => {
      cancelAnimationFrame(raf);
      ro?.disconnect();
      mo?.disconnect();
    };
  }, []);

  const toggleParagraph = (target: EventTarget | null) => {
    const p = (target instanceof Element ? target : null)?.closest<HTMLElement>("[data-compact-p]");
    if (!p) return;
    if (window.getSelection?.()?.toString()) return;
    const next = p.dataset.compactP === "expanded" ? "collapsed" : "expanded";
    if (next === "expanded") expandedRef.current.add(p);
    else expandedRef.current.delete(p);
    setCompactState(p, next);
  };

  const onClick = (e: MouseEvent<HTMLDivElement>) => toggleParagraph(e.target);
  const onKeyDown = (e: KeyboardEvent<HTMLDivElement>) => {
    if (e.key !== "Enter" && e.key !== " ") return;
    const p = (e.target instanceof Element ? e.target : null)?.closest<HTMLElement>("[data-compact-p]");
    if (!p || e.target !== p) return;
    e.preventDefault();
    toggleParagraph(p);
  };

  return (
    <div
      ref={panelRef}
      role="tabpanel"
      id={PANEL_ID}
      aria-labelledby={searching ? undefined : tabId(tab)}
      data-settings-panel=""
      data-settings-tab={tab}
      data-settings-searching={searching ? "true" : undefined}
      onClick={onClick}
      onKeyDown={onKeyDown}
      className="contents"
    >
      {shown}
      {searching && noMatches && (
        <div
          data-compact-ignore=""
          style={{ columnSpan: "all" }}
          className="bg-shade-121215 border border-white/5 rounded-2xl p-6 text-center space-y-3 shadow-xl"
        >
          <p className="text-sm text-zinc-400">No settings match “{query.trim()}”.</p>
          <button
            type="button"
            onClick={() => setSettingsQuery("")}
            className="px-3.5 h-8 rounded-lg border border-white/10 bg-white/5 text-xs font-semibold text-zinc-200 hover:bg-white/10"
          >
            Clear search
          </button>
        </div>
      )}
    </div>
  );
}
