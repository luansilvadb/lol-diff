// The spells and starting items of the strip.
import type { Build } from '../../../core/recommendation/generatedTypes.ts';
import { ItemIcon, SummonerIcon } from '../../database/index.ts';

export function KitIcons({ build: { spells, starters } }: { build: Build }) {
  return (
    <div className="draft-kit-icons">
      <span className="draft-kit-spells">{spells.ids.map((id) => <SummonerIcon key={id} id={id} />)}</span>
      <span className="draft-kit-starters">{starters.map((s) => <ItemIcon key={s.id} id={s.id} size="sm" count={s.count} />)}</span>
    </div>
  );
}
