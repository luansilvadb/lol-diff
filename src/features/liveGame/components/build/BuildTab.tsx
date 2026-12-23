// Everything about the build: the buy order with its parts, the player's figures, the skill
// order and the situational items.
import type { PlayingGame } from '../../../../core/live/types.ts';
import type { GameBuild } from '../../gameModel.ts';
import { BuyOrderCard } from './BuyOrderCard.tsx';
import { MyFigures } from './MyFigures.tsx';
import { SituationalCard } from './SituationalCard.tsx';
import { SkillOrderCard } from './SkillOrderCard.tsx';

export function BuildTab({ game, data }: { game: PlayingGame; data: GameBuild }) {
  return (
    <div className="lv-build">
      <BuyOrderCard game={game} data={data} />
      <div className="lv-right">
        <MyFigures game={game} enemyId={data.opp ? data.opp.championId : null} />
        <SkillOrderCard build={data.build} game={game} />
        <SituationalCard game={game} data={data} />
      </div>
    </div>
  );
}
