// The portraits of the champions, the best first, with the filters over them.
import { useState } from 'react';
import type { ProgressReading } from '../../../core/data/types.ts';
import { useViewState } from '../../../shared/hooks/useViewState.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { FilterChip } from '../../../shared/ui/FilterChip.tsx';
import { SearchField } from '../../../shared/ui/SearchField.tsx';
import type { GameData } from '../../database/index.ts';
import { FILTERS, search, standings, type Filter, type Picked, type Pool } from '../standings.ts';
import { filterText } from '../text.ts';
import { AlbumCell } from './AlbumCell.tsx';

interface Props { data: GameData; reading: ProgressReading; pool: Pool; picked: Picked | null; onPick: (picked: Picked) => void }

export function Album({ data, reading, pool, picked, onPick }: Props) {
  const t = useT();
  const [filter, setFilter] = useViewState<Filter>('progress.filter', 'all');
  const [query, setQuery] = useState('');
  const all = standings(data.champions, reading, filter, pool);
  const list = search(all, query);
  return (
    <>
      <div className="pr-filters">
        <div className="set-filter" role="group" aria-label={t('settings.poolFilter')}>
          {FILTERS.map((one) => <FilterChip key={one} group="progress" active={filter === one} onClick={() => setFilter(one)}>{filterText(one, t)}</FilterChip>)}
        </div>
        <SearchField label={t('settings.poolSearch')} value={query} onChange={setQuery} />
      </div>
      {list.length ? (
        <div className="pr-cells">
          {list.map((one) => (
            <AlbumCell key={`${one.id} ${one.role}`} one={one} withRole={filter !== 'all'} on={picked?.id === one.id && picked.role === one.role}
              onPick={() => onPick({ id: one.id, role: one.role })} />
          ))}
        </div>
      ) : <p className="pr-nobody" role="status">{t(all.length ? 'settings.poolNoMatch' : 'progress.noPool')}</p>}
    </>
  );
}
