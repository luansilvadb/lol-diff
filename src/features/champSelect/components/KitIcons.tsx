// The spells and starting items of the strip, each pair in its place from the start.
import type { Build } from '../../../core/recommendation/generatedTypes.ts';
import { Ghost } from '../../builds/index.ts';
import { ItemIcon, SummonerIcon } from '../../database/index.ts';

interface Props { spells: Build['spells']['ids'] | null | undefined; starters: Build['starters'] | null | undefined }

export function KitIcons({ spells, starters }: Props) {
  const waiting = <Ghost shape="item-icon" count={2} />;
  return (
    <div className="draft-kit-icons">
      <span className="draft-kit-spells">{spells ? spells.map((id) => <SummonerIcon key={id} id={id} />) : waiting}</span>
      <span className="draft-kit-starters">{starters ? starters.map((s) => <ItemIcon key={s.id} id={s.id} size="sm" count={s.count} />) : waiting}</span>
    </div>
  );
}
