// The type chips, with how many games each leaves, and the order of the list.
import { useT } from '../../../shared/i18n/useT.ts';
import { ActiveLine } from '../../../shared/ui/motion/ActiveLine.tsx';
import { QUEUE_TYPES } from '../historyModel.ts';
import { SORT_KEYS, type MatchFilters, type MatchList } from '../matchList.ts';

interface Props { list: MatchList; filters: MatchFilters; onFilters: (filters: MatchFilters) => void }

export function MatchFilterBar({ list, filters, onFilters }: Props) {
  const t = useT();
  // The chosen type stays on the bar even without games, so it can be left.
  const types = ['all', ...QUEUE_TYPES.filter((k) => list.counts[k] || filters.type === k)];
  return (
    <div className="hs-filters">
      {types.map((k) => (
        <button key={k} type="button" className="hs-chip" aria-pressed={filters.type === k} onClick={() => onFilters({ ...filters, type: k })}>
          {k === 'all' ? t('history.allTypes') : t(`queue.${k}`)}
          <span className="num">{k === 'all' ? list.ofChampion : list.counts[k] || 0}</span>
          {filters.type === k ? <ActiveLine group="queue" /> : null}
        </button>
      ))}
      <label className="hs-sort">
        {t('history.sortBy')}
        <select value={filters.sort} onChange={(e) => onFilters({ ...filters, sort: e.target.value })}>
          {SORT_KEYS.map((k) => <option key={k} value={k}>{t(`history.sort.${k}`)}</option>)}
        </select>
      </label>
    </div>
  );
}
