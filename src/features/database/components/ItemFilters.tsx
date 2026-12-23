// The item list's filters: the category and one stat the item must give.
import { useT } from '../../../shared/i18n/useT.ts';
import { FilterChip } from '../../../shared/ui/FilterChip.tsx';
import { ITEM_STATS, type ItemFilter } from '../libraryModel.ts';

interface Props { filter: ItemFilter; categories: string[]; onChange: (next: Partial<ItemFilter>) => void }

export function ItemFilters({ filter, categories, onChange }: Props) {
  const t = useT();
  return (
    <div className="lib-filters lib-categories">
      {[null, ...categories].map((c) => (
        <FilterChip key={c ?? 'all'} group="category" active={filter.category === c} onClick={() => onChange({ category: c })}>
          {t(c ? `category.${c}` : 'category.all')}
        </FilterChip>
      ))}
      <label className="lib-stat">
        {t('items.statFilter')}
        <select value={filter.stat ?? ''} onChange={(e) => onChange({ stat: e.target.value || null })}>
          <option value="">{t('category.all')}</option>
          {ITEM_STATS.map((s) => <option key={s} value={s}>{t(`stat.${s}`)}</option>)}
        </select>
      </label>
    </div>
  );
}
