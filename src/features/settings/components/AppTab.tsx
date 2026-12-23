// "Application": what the app does on its own, the language, the League folder and the
// simulated match.
import type { SettingsData } from '../../../core/settings/defaults.ts';
import { useService, useStore } from '../../../shared/hooks/services.tsx';
import { useT } from '../../../shared/i18n/useT.ts';
import { useSaveSettings } from '../hooks/useSaveSettings.ts';
import { SettingsService } from '../SettingsService.ts';
import { DemoCard } from './DemoCard.tsx';
import { LanguageAndFolder } from './LanguageAndFolder.tsx';
import { SettingGroup } from './SettingGroup.tsx';
import { SwitchRow } from './SwitchRow.tsx';

const SWITCHES = ['autoOpenDraft', 'autoOpenLive', 'alwaysOnTop'] as const;

export function AppTab() {
  const t = useT();
  const { settings } = useStore(useService(SettingsService).store);
  const save = useSaveSettings();
  return (
    <div className="set-stack">
      <SettingGroup title={t('settings.window')} hint={t('settings.windowHint')}>
        <div className="sup set-card">
          {SWITCHES.map((key) => (
            <SwitchRow key={key} label={t(`settings.${key}`)} hint={t(`settings.${key}Hint`)} on={settings[key]}
              onToggle={() => save({ [key]: !settings[key] } as Partial<SettingsData>)} />
          ))}
        </div>
      </SettingGroup>
      <SettingGroup title={t('settings.languageAndFolder')}>
        <LanguageAndFolder />
      </SettingGroup>
      <SettingGroup title={t('demo.title')} hint={t('settings.demoHint')}>
        <DemoCard />
      </SettingGroup>
    </div>
  );
}
