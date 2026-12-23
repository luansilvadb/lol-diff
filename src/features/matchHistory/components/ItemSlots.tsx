// The build of a match in six places; the empty ones keep the column aligned.
import { ItemIcon, useGameData } from '../../database/index.ts';

const SLOTS = 6;

export function ItemSlots({ ids }: { ids: number[] }) {
  const data = useGameData();
  const items = data.bought(ids).slice(0, SLOTS);
  return (
    <span className="hs-items">
      {Array.from({ length: SLOTS }, (_, i) => (items[i] ? <ItemIcon key={i} id={items[i]} /> : <span key={i} />))}
    </span>
  );
}
