// "Updates": the app and the legal notice. The game data updates by itself.
import { useT } from '../../../shared/i18n/useT.ts';
import { UpdateSection } from '../../appUpdate/index.ts';
import { SettingGroup } from './SettingGroup.tsx';

export function UpdatesTab({ version }: { version: string }) {
  const t = useT();
  return (
    <div className="set-stack set-versions">
      <SettingGroup title={t('app.name')} hint={t('settings.selfUpdate')}>
        <UpdateSection version={version} />
      </SettingGroup>
      <SettingGroup title={t('settings.legal')}>
        <p className="set-legal">{t('settings.disclaimer')}</p>
      </SettingGroup>
    </div>
  );
}
