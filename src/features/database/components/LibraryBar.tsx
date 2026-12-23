// The top of the Library: the choice between champions and items (with how many there are) and
// the search of the chosen one.
import { useService } from '../../../shared/hooks/services.tsx';
import { useT } from '../../../shared/i18n/useT.ts';
import { Navigator, ViewMemory } from '../../../shared/lib/Navigator.ts';
import { useGameData } from '../hooks/useGameData.ts';
import { FilterChip } from './FilterChip.tsx';

const SECTIONS = ['champions', 'items'] as const;

interface Props { section: (typeof SECTIONS)[number]; query: string; onQuery: (query: string) => void; autoFocus?: boolean }

export function LibraryBar({ section, query, onQuery, autoFocus = false }: Props) {
  const t = useT();
  const nav = useService(Navigator);
  const memory = useService(ViewMemory);
  const data = useGameData();
  const counts = { champions: data.champions.length, items: data.items.length };
  // Changing what is listed starts from an empty search.
  const open = (next: (typeof SECTIONS)[number]) => {
    if (next === section) return;
    const saved = memory.get<{ query: string } | null>(`${next}.filters`, null);
    if (saved) memory.set(`${next}.filters`, { ...saved, query: '' });
    nav.navigate(next);
  };
  return (
    <header className="lib-head">
      <h1 className="cap">{t('library.title')}</h1>
      <div className="lib-modes" role="group" aria-label={t('library.title')}>
        {SECTIONS.map((s) => (
          <FilterChip key={s} active={s === section} onClick={() => open(s)}>
            {`${t(`${s}.title`)} `}<span className="num lib-count">{String(counts[s])}</span>
          </FilterChip>
        ))}
      </div>
      <input type="search" className="lib-search" aria-label={t(`${section}.search`)} placeholder={t(`${section}.search`)}
        value={query} autoFocus={autoFocus} onChange={(e) => onQuery(e.target.value)} />
    </header>
  );
}
