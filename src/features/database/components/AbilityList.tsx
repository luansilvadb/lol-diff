// The passive and the four abilities of a champion.
import type { UiChampion } from '../types.ts';
import { Ability } from './Ability.tsx';

export function AbilityList({ champion: c }: { champion: UiChampion }) {
  return (
    <ul className="cp-abilities">
      <Ability hotkey={null} ability={c.passive} />
      {c.spells.map((s) => <Ability key={s.key} hotkey={s.key} ability={s} />)}
    </ul>
  );
}
