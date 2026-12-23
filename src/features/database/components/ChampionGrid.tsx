// The champions that pass the filters; the heading says how many when they narrow the list. A
// different role or class (not each letter typed) brings its champions in.
import { useRef } from 'react';
import { useEntrance } from '../../../shared/hooks/useEntrance.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import type { UiChampion } from '../types.ts';
import { ChampIcon } from './ChampIcon.tsx';

interface Props { list: UiChampion[]; filtered: boolean; replay: string; onOpen: (id: string) => void }

export function ChampionGrid({ list, filtered, replay, onOpen }: Props) {
  const t = useT();
  const count = list.length === 1 ? t('champions.one') : t('champions.count', { n: list.length });
  const title = filtered ? (list.length ? count : t('champions.none')) : t('champions.all');
  const grid = useRef<HTMLUListElement>(null);
  useEntrance(grid, replay, { from: 'scale(0.86)' });
  return (
    <section>
      <h2 className="cap lib-heading" role="status">{title}</h2>
      <ul ref={grid} className="lib-grid">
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
