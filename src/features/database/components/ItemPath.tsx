// One side of an item's build path: its components, or what it builds into.
import { useTranslator } from '../../../shared/i18n/useT.ts';
import { useGameData } from '../hooks/useGameData.ts';
import { ItemIcon } from './ItemIcon.tsx';

export function ItemPath({ title, ids, onSelect }: { title: string; ids: number[]; onSelect: (id: number) => void }) {
  const { locale } = useTranslator();
  const data = useGameData();
  // A component can appear twice (two of the same item).
  const known = ids.map((id) => data.item(id)).filter((i) => !!i);
  if (!known.length) return null;
  return (
    <div>
      <h3>{title}</h3>
      <ul className="lib-path">
        {known.map((i, n) => (
          <li key={`${i.id}-${n}`}>
            <button type="button" className="lib-item" onClick={() => onSelect(i.id)}>
              <ItemIcon id={i.id} />
              <span>{i.name}</span>
              <span className="num lib-price">{i.gold.total.toLocaleString(locale)}</span>
            </button>
          </li>
        ))}
      </ul>
    </div>
  );
}
