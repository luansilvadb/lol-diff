// The title of the screen, its tabs, the note that a change was saved and what a tab says there.
import { AnimatePresence } from 'motion/react';
import * as m from 'motion/react-m';
import type { ReactNode } from 'react';
import { useT } from '../../../shared/i18n/useT.ts';
import { LEAVE, OPEN } from '../../../shared/ui/motion/transitions.ts';
import { ViewChip } from '../../../shared/ui/ViewChip.tsx';
import type { SettingsTab } from '../tabs.ts';

interface Props { tabs: readonly SettingsTab[]; tab: SettingsTab; onTab: (tab: SettingsTab) => void; saved: boolean; children?: ReactNode }

export function SettingsHeader({ tabs, tab, onTab, saved, children }: Props) {
  const t = useT();
  return (
    <div className="set-head">
      <h1>{t('settings.title')}</h1>
      <div className="set-tabs" role="group" aria-label={t('settings.tabs')}>
        {tabs.map((id) => <ViewChip key={id} group="settings" active={tab === id} onClick={() => onTab(id)}>{t(`settings.tab.${id}`)}</ViewChip>)}
      </div>
      <span className="set-saved" role="status">
        <AnimatePresence>
          {saved ? (
            <m.span key="saved" initial={{ opacity: 0, x: 12 }} animate={{ opacity: 1, x: 0 }} exit={{ opacity: 0, transition: LEAVE }} transition={OPEN}>
              <svg viewBox="0 0 24 24" aria-hidden="true"><m.path d="M5 12.5l4.5 4.5L19 7.5" initial={{ pathLength: 0 }} animate={{ pathLength: 1 }} transition={{ duration: 0.3, delay: 0.08 }} /></svg>
              {t('settings.saved')}
            </m.span>
          ) : null}
        </AnimatePresence>
      </span>
      {children}
    </div>
  );
}
