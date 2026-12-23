// The player's runes against the suggestion, and the enemies' keystones.
import type { PlayingGame } from '../../../../core/live/types.ts';
import type { LiveData } from '../../types.ts';
import { EnemyRunes } from './EnemyRunes.tsx';
import { MyRunes } from './MyRunes.tsx';

export function RunesTab({ game, data }: { game: PlayingGame; data: LiveData }) {
  return (
    <div className="lv-runes-tab">
      <MyRunes game={game} data={data} />
      <EnemyRunes enemies={data.guide.enemies} opponent={data.opp ? data.opp.championId : null} />
    </div>
  );
}
