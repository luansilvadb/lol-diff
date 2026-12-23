// The views of the screen, as a tab list: the arrow keys move between them.
import { useRef } from 'react';
import { useT } from '../../../shared/i18n/useT.ts';
import { ActivePill } from '../../../shared/ui/motion/ActivePill.tsx';
import { HISTORY_TABS, type HistoryTab } from '../types.ts';

export function HistoryTabs({ tab, onTab }: { tab: HistoryTab; onTab: (tab: HistoryTab) => void }) {
  const t = useT();
  const refs = useRef<(HTMLButtonElement | null)[]>([]);
  return (
    <div className="hs-tabs pill-tabs" role="tablist" aria-label={t('history.tabs')}
      onKeyDown={(e) => {
        // The arrows go round, as tab lists do.
        const at = HISTORY_TABS.indexOf(tab);
        const to: Record<string, number> = { ArrowLeft: at - 1, ArrowRight: at + 1, Home: 0, End: HISTORY_TABS.length - 1 };
        if (!(e.key in to)) return;
        const next = (to[e.key] + HISTORY_TABS.length) % HISTORY_TABS.length;
        e.preventDefault();
        onTab(HISTORY_TABS[next]);
        refs.current[next]?.focus();
      }}>
      {HISTORY_TABS.map((k, i) => (
        <button key={k} ref={(el) => { refs.current[i] = el; }} type="button" role="tab" id={`history-tab-${k}`} aria-controls="history-panel"
          aria-selected={tab === k} tabIndex={tab === k ? 0 : -1} onClick={() => onTab(k)}>
          {tab === k ? <ActivePill group="history" /> : null}
          {t(`history.tab.${k}`)}
        </button>
      ))}
    </div>
  );
}
