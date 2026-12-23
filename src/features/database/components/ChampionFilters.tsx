// The champion list's filters: the role it is played in and its class.
import { ROLES } from '../../../core/data/types.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { FilterChip } from '../../../shared/ui/FilterChip.tsx';
import { CHAMPION_TAGS, type ChampionFilter } from '../libraryModel.ts';

export function ChampionFilters({ filter, onChange }: { filter: ChampionFilter; onChange: (next: ChampionFilter) => void }) {
  const t = useT();
  const group = (key: 'role' | 'tag', values: readonly string[], label: string, all: string) => (
    <div className="lib-group" role="group" aria-label={label}>
      <span className="lib-label" aria-hidden="true">{label}</span>
      <FilterChip group={key} active={!filter[key]} label={all} onClick={() => onChange({ ...filter, [key]: null })}>{t('tag.all')}</FilterChip>
      {values.map((v) => (
        <FilterChip key={v} group={key} active={filter[key] === v} onClick={() => onChange({ ...filter, [key]: v })}>{t(`${key}.${v}`)}</FilterChip>
      ))}
    </div>
  );
  return (
    <div className="lib-filters">
      {group('role', ROLES, t('champions.role'), t('champions.allRoles'))}
      {group('tag', CHAMPION_TAGS, t('champions.class'), t('champions.allClasses'))}
    </div>
  );
}
