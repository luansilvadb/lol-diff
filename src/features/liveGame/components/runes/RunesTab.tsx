// The player's runes against the suggestion, and the enemies' keystones.
import type { TabProps } from '../../types.ts';
import { EnemyRunes } from './EnemyRunes.tsx';
import { MyRunes } from './MyRunes.tsx';

export function RunesTab({ game, opp, data, found }: TabProps) {
  return (
    <div className="lv-runes-tab">
      <MyRunes game={game} data={data} found={found} />
      <EnemyRunes enemies={game.enemies} opponent={opp?.name ?? null} />
    </div>
  );
}
