// The app's language and where League is installed.
import { useId } from 'react';
import { useService, useStore } from '../../../shared/hooks/services.tsx';
import { LANGUAGE_CODES } from '../../../shared/i18n/Translator.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { ClientService } from '../../client/index.ts';
import { useFollowedText } from '../hooks/useFollowedText.ts';
import { useSaveSettings } from '../hooks/useSaveSettings.ts';
import { SettingsService } from '../SettingsService.ts';

const LANGUAGE_NAMES: Record<string, string> = { 'pt-BR': 'Português (Brasil)', en: 'English' };

export function LanguageAndFolder() {
  const t = useT();
  const { settings: { language, leagueDir } } = useStore(useService(SettingsService).store);
  const { lcu } = useStore(useService(ClientService).store);
  const save = useSaveSettings();
  const [folder, setFolder] = useFollowedText(leagueDir);
  const id = useId();
  let found = 'settings.leagueDirMissing';
  if (lcu.connected) found = leagueDir ? 'settings.leagueDirSet' : 'settings.leagueDirFound';
  const saveFolder = (value: string) => { if (value.trim() !== leagueDir) save({ leagueDir: value.trim() }); };
  return (
    <div className="sup set-card">
      <div className="set-row">
        <label className="set-row-text" htmlFor={`${id}-language`}><strong>{t('settings.language')}</strong></label>
        <select id={`${id}-language`} className="select" value={language} onChange={(e) => save({ language: e.target.value })}>
          {LANGUAGE_CODES.map((l) => <option key={l} value={l}>{LANGUAGE_NAMES[l] || l}</option>)}
        </select>
      </div>
      <div className="set-row">
        <div className="set-row-text">
          <label htmlFor={`${id}-folder`}><strong>{t('settings.leagueDir')}</strong></label>
          <span className="set-note">{t(found)}</span>
        </div>
        <input id={`${id}-folder`} className="input set-folder" value={folder} placeholder="T:\Riot Games\League of Legends" spellCheck={false}
          onChange={(e) => setFolder(e.target.value)} onBlur={(e) => saveFolder(e.target.value)} onKeyDown={(e) => { if (e.key === 'Enter') saveFolder(e.currentTarget.value); }} />
      </div>
    </div>
  );
}
