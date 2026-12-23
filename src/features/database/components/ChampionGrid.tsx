// The champions that pass the filters; the heading says how many when they narrow the list.
import { useT } from '../../../shared/i18n/useT.ts';
import type { UiChampion } from '../types.ts';
import { ChampIcon } from './ChampIcon.tsx';

interface Props { list: UiChampion[]; filtered: boolean; onOpen: (id: string) => void }

export function ChampionGrid({ list, filtered, onOpen }: Props) {
  const t = useT();
  const count = list.length === 1 ? t('champions.one') : t('champions.count', { n: list.length });
  const title = filtered ? (list.length ? count : t('champions.none')) : t('champions.all');
  return (
    <section>
      <h2 className="cap lib-heading" role="status">{title}</h2>
      <ul className="lib-grid">
        {list.map((c) => {
          const roles = c.positions.map((p) => t(`role.${p}`)).join(', ');
          return (
            <li key={c.id}>
              <button type="button" className="lib-tile" onClick={() => onOpen(c.id)}>
                <ChampIcon id={c.id} title={`${c.name}: ${roles}`} />
                <span>{c.name}</span>
              </button>
            </li>
          );
        })}
      </ul>
    </section>
  );
}
