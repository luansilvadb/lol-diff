// The champions of the chosen role, or of the whole game: a click puts one in the pool or takes
// it out.
import { useState, type RefObject } from 'react';
import type { Role } from '../../../core/data/types.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { FilterChip } from '../../../shared/ui/FilterChip.tsx';
import { SearchField } from '../../../shared/ui/SearchField.tsx';
import { useGameData } from '../../database/index.ts';
import { poolChoices } from '../pool.ts';
import { ChampionCell } from './ChampionCell.tsx';

interface Props {
  role: Role;
  pool: string[];
  query: string;
  onQuery: (query: string) => void;
  search: RefObject<HTMLInputElement | null>;
  onToggle: (id: string) => void;
}

export function ChampionChoice({ role, pool, query, onQuery, search, onToggle }: Props) {
  const t = useT();
  const data = useGameData();
  const [all, setAll] = useState(false);
  const title = t(`settings.poolOf.${role}`);
  const list = poolChoices(data.champions, { query, role, all, pool });
  const everyone = !!query.trim() || all;
  const show = (value: boolean) => { setAll(value); onQuery(''); };
  return (
    <section className="sup set-panel set-choose" aria-label={title}>
      <div className="set-choose-head">
        <h2 className="set-h2">{title}</h2>
        <span className="set-note">{t('settings.poolPick')}</span>
      </div>
      <SearchField ref={search} label={t('settings.poolSearch')} value={query} onChange={onQuery} />
      <div className="set-filter" role="group" aria-label={t('settings.poolFilter')}>
        <FilterChip group="pool" active={!everyone} onClick={() => show(false)}>{t('settings.poolFromRole')}</FilterChip>
        <FilterChip group="pool" active={everyone} onClick={() => show(true)}>{t('settings.poolAll')}</FilterChip>
      </div>
      <div className="set-champs">
        <div className="set-champ-grid">
          {list.map((c) => <ChampionCell key={c.id} id={c.id} name={c.name} on={pool.includes(c.id)} onToggle={onToggle} />)}
        </div>
        {list.length ? null : <p className="set-nomatch">{t('settings.poolNoMatch')}</p>}
      </div>
    </section>
  );
}
