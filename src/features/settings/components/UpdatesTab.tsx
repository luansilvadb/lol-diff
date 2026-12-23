// "Updates": the app, the game data and the legal notice.
import { useT } from '../../../shared/i18n/useT.ts';
import { UpdateSection } from '../../appUpdate/index.ts';
import { DatabaseCard } from './DatabaseCard.tsx';
import { SettingGroup } from './SettingGroup.tsx';

export function UpdatesTab({ version }: { version: string }) {
  const t = useT();
  return (
    <div className="set-stack set-versions">
      <SettingGroup title={t('app.name')} hint={t('settings.selfUpdate')}>
        <UpdateSection version={version} />
      </SettingGroup>
      <SettingGroup title={t('settings.gameData')} hint={t('settings.gameDataHint')}>
        <DatabaseCard />
      </SettingGroup>
      <SettingGroup title={t('settings.legal')}>
        <p className="set-legal">{t('settings.disclaimer')}</p>
      </SettingGroup>
    </div>
  );
}
