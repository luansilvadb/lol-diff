// Which key Flash goes on when the app applies the summoner spells.
import { useService, useStore } from '../../../shared/hooks/services.tsx';
import { useT } from '../../../shared/i18n/useT.ts';
import { useMaybeGameData } from '../../database/index.ts';
import { useSaveSettings } from '../hooks/useSaveSettings.ts';
import { SettingsService } from '../SettingsService.ts';

const FLASH = 4;

export function FlashKey() {
  const t = useT();
  const data = useMaybeGameData();
  const { settings: { flashOnD } } = useStore(useService(SettingsService).store);
  const save = useSaveSettings();
  const icon = data?.summoner(FLASH)?.icon;
  const key = (label: 'D' | 'F') => (
    <button type="button" className="set-key cap" aria-pressed={flashOnD === (label === 'D')} onClick={() => save({ flashOnD: label === 'D' })}>{label}</button>
  );
  return (
    <section className="sup set-panel set-flash" aria-label={t('settings.flashKey')}>
      {data && icon ? <img src={data.asset(icon)} alt="" /> : null}
      <div>
        <h2 className="set-h3">{t('settings.flashKey')}</h2>
        <span className="set-note">{t('settings.flashHint')}</span>
      </div>
      <div className="set-flash-keys" role="group" aria-label={t('settings.flashKey')}>{key('D')}{key('F')}</div>
    </section>
  );
}
