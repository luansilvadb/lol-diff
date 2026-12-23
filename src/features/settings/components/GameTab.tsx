// "Your game": the champion pool per role, the champions to put in it and the Flash key, all
// kept per League account.
import { useRef, useState } from 'react';
import type { Role } from '../../../core/data/types.ts';
import { useService, useStore } from '../../../shared/hooks/services.tsx';
import { useViewState } from '../../../shared/hooks/useViewState.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { AccountService } from '../../account/index.ts';
import { useMaybeGameData } from '../../database/index.ts';
import { useSaveSettings } from '../hooks/useSaveSettings.ts';
import { togglePool } from '../pool.ts';
import { SettingsService } from '../SettingsService.ts';
import { ChampionChoice } from './ChampionChoice.tsx';
import { FlashKey } from './FlashKey.tsx';
import { PoolPanel } from './PoolPanel.tsx';

export function GameTab({ onDownload }: { onDownload: () => void }) {
  const t = useT();
  const data = useMaybeGameData();
  const { settings: { pool } } = useStore(useService(SettingsService).store);
  const { profile } = useStore(useService(AccountService).store);
  const save = useSaveSettings();
  const [role, setRole] = useViewState<Role>('settings.role', 'MIDDLE');
  const [query, setQuery] = useState('');
  const search = useRef<HTMLInputElement>(null);
  const toggle = (lane: Role, id: string) => save({ pool: togglePool(pool, lane, id) });
  const choose = (lane: Role) => { setRole(lane); setQuery(''); };
  return (
    <div className="set-game">
      <div className="set-col">
        {data ? (
          <PoolPanel pool={pool} role={role} onRole={choose} onToggle={toggle} onAdd={(lane) => { choose(lane); search.current?.focus(); }} />
        ) : (
          <section className="sup set-panel set-nodata">
            <h2 className="set-h2">{t('settings.pool')}</h2>
            <span className="set-note">{t('settings.poolNoData')}</span>
            <button type="button" className="btn primary" onClick={onDownload}>{t('settings.goToUpdates')}</button>
          </section>
        )}
        <FlashKey />
        <span className="set-note set-account">
          {profile && profile.gameName ? t('settings.profileNote', { name: `${profile.gameName}#${profile.tagLine}` }) : t('settings.noProfileNote')}
        </span>
      </div>
      {data ? <ChampionChoice role={role} pool={pool[role] || []} query={query} onQuery={setQuery} search={search} onToggle={(id) => toggle(role, id)} /> : null}
    </div>
  );
}
