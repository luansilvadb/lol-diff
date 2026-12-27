// The top of the Library: the choice between champions, items (with how many there are) and the
// strongest ones, then the search of the chosen list or where its figures come from.
import { useService } from '../../../shared/hooks/services.tsx';
import { useT } from '../../../shared/i18n/useT.ts';
import { Navigator, ViewMemory, type LibraryName } from '../../../shared/lib/Navigator.ts';
import { SearchField } from '../../../shared/ui/SearchField.tsx';
import { ViewChip } from '../../../shared/ui/ViewChip.tsx';
import { hasForce } from '../../force/index.ts';
import { useGameData } from '../hooks/useGameData.ts';

interface Search { section: 'champions' | 'items'; query: string; onQuery: (query: string) => void; autoFocus?: boolean }
interface Source { section: 'force'; note: string }

export function LibraryBar(props: Search | Source) {
  const { section } = props;
  const t = useT();
  const nav = useService(Navigator);
  const memory = useService(ViewMemory);
  const data = useGameData();
  const counts = { champions: data.champions.length, items: data.items.length, force: null };
  const sections: LibraryName[] = hasForce(data) ? ['champions', 'items', 'force'] : ['champions', 'items'];
  // Changing what is listed starts from an empty search.
  const open = (next: LibraryName) => {
    if (next === section) return;
    const saved = memory.get<{ query: string } | null>(`${next}.filters`, null);
    if (saved) memory.set(`${next}.filters`, { ...saved, query: '' });
    nav.navigate(next);
  };
  return (
    <header className="lib-head">
      <h1 className="cap">{t('library.title')}</h1>
      <div className="lib-modes" role="group" aria-label={t('library.title')}>
        {sections.map((s) => (
          <ViewChip key={s} group="library" active={s === section} onClick={() => open(s)}>
            {t(`${s}.title`)}{counts[s] === null ? null : <> <span className="num lib-count">{String(counts[s])}</span></>}
          </ViewChip>
        ))}
      </div>
      {props.section === 'force'
        ? <p className="num lib-source">{props.note}</p>
        : <SearchField label={t(`${section}.search`)} value={props.query} onChange={props.onQuery} autoFocus={props.autoFocus} />}
    </header>
  );
}
