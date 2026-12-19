// The open servers' ticks for one AI tab (#356, #363): tick to share, untick
// to stop, and All or None in one command each. In the AI side pane and in
// the AI panel (the title bar's AI button), as Broadcast's menu lists them.
import { AiTab, SHARE_ALL_MAX, sharedOf } from "../util/ai";

/// The open servers' ticks for one AI tab (#356): tick to share, untick to
/// stop, and All or None in one command each.
export const ServerPicks = ({ tab, open, disabled, onShare, onUnshare }: {
  tab: AiTab;
  open: { id: string; name: string }[];
  disabled: boolean;
  onShare: (tabs: { id: string; name: string }[]) => void;
  onUnshare: (sessionIds: string[]) => void;
}) => {
  const on = new Set(sharedOf(open, tab).map((s) => s.id));
  const off = open.filter((s) => !on.has(s.id)).slice(0, SHARE_ALL_MAX);
  const small = "h-6 px-2 rounded border border-white/10 text-[10px] font-bold uppercase tracking-wider text-zinc-300 hover:border-primary/40 hover:text-primary disabled:opacity-40 disabled:pointer-events-none";
  return (
    <div className="shrink-0 max-h-52 overflow-y-auto custom-scrollbar px-3 py-1.5 border-b border-white/5 text-[11px]" role="group" aria-label={`Servers shared with ${tab.label}`}>
      <div className="flex items-center gap-1.5 mb-1">
        <span className="flex-1 min-w-0 text-zinc-500 leading-snug">Ticked: {tab.label} may ask to run commands there. Each waits for your Allow, unless its server is set otherwise.</span>
        <button type="button" className={small} disabled={disabled || off.length === 0} onClick={() => onShare(off)}>All</button>
        <button type="button" className={small} disabled={disabled || on.size === 0} onClick={() => onUnshare([...on].slice(0, SHARE_ALL_MAX))}>None</button>
      </div>
      {open.map((s) => (
        <label key={s.id} className="flex items-center gap-2 py-0.5 text-zinc-300 cursor-pointer select-none">
          <input
            type="checkbox"
            className="accent-primary"
            checked={on.has(s.id)}
            disabled={disabled}
            onChange={() => (on.has(s.id) ? onUnshare([s.id]) : onShare([s]))}
          />
          <span className="truncate">{s.name}</span>
        </label>
      ))}
    </div>
  );
};
