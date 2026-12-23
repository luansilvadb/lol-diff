// The title of the screen, the four tabs and the note that a change was saved.
import { useT } from '../../../shared/i18n/useT.ts';
import { SETTINGS_TABS, type SettingsTab } from '../tabs.ts';
import { TabChip } from './TabChip.tsx';

export function SettingsHeader({ tab, onTab, saved }: { tab: SettingsTab; onTab: (tab: SettingsTab) => void; saved: boolean }) {
  const t = useT();
  return (
    <div className="set-head">
      <h1>{t('settings.title')}</h1>
      <div className="set-tabs" role="group" aria-label={t('settings.tabs')}>
        {SETTINGS_TABS.map((id) => <TabChip key={id} on={tab === id} onClick={() => onTab(id)}>{t(`settings.tab.${id}`)}</TabChip>)}
      </div>
      <span className="set-saved" role="status">
        {saved ? <><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M5 12.5l4.5 4.5L19 7.5" /></svg>{t('settings.saved')}</> : null}
      </span>
    </div>
  );
}
