// The list of games with its filters; sorted by champion or type it is split under headings.
import { useRef } from 'react';
import { useEntrance } from '../../../shared/hooks/useEntrance.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { percent } from '../../../shared/lib/format.ts';
import { useGameData } from '../../database/index.ts';
import { count } from '../historyText.ts';
import { useListPlace } from '../hooks/useListPlace.ts';
import type { MatchFilters, MatchList } from '../matchList.ts';
import { MatchFilterBar } from './MatchFilterBar.tsx';
import { MatchRow } from './MatchRow.tsx';

interface Props {
  list: MatchList;
  filters: MatchFilters;
  onFilters: (filters: MatchFilters) => void;
  // Ids of the matches the app recorded.
  recorded: Set<string>;
  onOpen: (id: string) => void;
  focusId: string | null;
}

export function MatchPanel({ list, filters, onFilters, recorded, onOpen, focusId }: Props) {
  const t = useT();
  const data = useGameData();
  const place = useListPlace('history.scroll', focusId);
  const panel = useRef<HTMLElement>(null);
  useEntrance(panel, [filters.champ, filters.type, filters.sort].join(), { first: false, items: '.hs-row, .hs-group', duration: 0.35 });
  return (
    <section ref={panel} className="sup hs-panel" aria-label={t('history.matches')}>
      <MatchFilterBar list={list} filters={filters} onFilters={(next) => { place.toTop(); onFilters(next); }} />
      <div className="hs-list" ref={place.ref} onScroll={place.onScroll}>
        {list.groups.map((group, i) => (
          <div key={group.key ?? i}>
            {group.key ? (
              <h3 className="hs-group">
                {filters.sort === 'type' ? t(`queue.${group.key}`) : data.champName(group.key)}
                <span className="num">{`${count(group.rows.length, 'history.gamesOne', 'history.gamesMany', t)}, ${percent(group.wins, group.rows.length)}%`}</span>
              </h3>
            ) : null}
            {group.rows.map((row) => <MatchRow key={row.g.id} row={row} recorded={recorded.has(String(row.g.id))} onOpen={onOpen} />)}
          </div>
        ))}
        {list.rows.length ? null : <p className="hs-none">{t(list.total ? 'history.noneForFilter' : 'history.noGames')}</p>}
      </div>
    </section>
  );
}
