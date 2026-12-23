// The screen's views, as a tab list: the arrow keys move between them.
import { useRef } from 'react';
import { useT } from '../../../../shared/i18n/useT.ts';
import { ActiveLine } from '../../../../shared/ui/motion/ActiveLine.tsx';
import type { TabId } from '../../types.ts';

export const TABS: TabId[] = ['now', 'build', 'enemies', 'teams', 'charts', 'runes'];

export function LiveTabs({ tab, onTab }: { tab: TabId; onTab: (tab: TabId) => void }) {
  const t = useT();
  const refs = useRef<(HTMLButtonElement | null)[]>([]);
  return (
    <div className="lv-tabs" role="tablist" aria-label={t('live.tabs')}
      onKeyDown={(e) => {
        // The arrows go round, as tab lists do.
        const at = TABS.indexOf(tab);
        const to: Record<string, number> = { ArrowLeft: at - 1, ArrowRight: at + 1, Home: 0, End: TABS.length - 1 };
        if (!(e.key in to)) return;
        const next = (to[e.key] + TABS.length) % TABS.length;
        e.preventDefault();
        onTab(TABS[next]);
        refs.current[next]?.focus();
      }}>
      {TABS.map((k, i) => (
        <button key={k} ref={(el) => { refs.current[i] = el; }} type="button" className="view-chip" role="tab" id={`live-tab-${k}`} aria-controls="live-panel"
          aria-selected={tab === k} tabIndex={tab === k ? 0 : -1} onClick={() => onTab(k)}>
          {t(`live.tab.${k}`)}
          {tab === k ? <ActiveLine group="live" /> : null}
        </button>
      ))}
    </div>
  );
}
