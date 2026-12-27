// Everything about the build: the buy order with its parts, the player's figures, the skill
// order and the situational items.
import type { TabProps } from '../../types.ts';
import { BuyOrderCard } from './BuyOrderCard.tsx';
import { MyFigures } from './MyFigures.tsx';
import { SituationalCard } from './SituationalCard.tsx';
import { SkillOrderCard } from './SkillOrderCard.tsx';

export function BuildTab({ game, opp, data, found }: TabProps) {
  return (
    <div className="lv-build">
      <BuyOrderCard data={data} found={found} />
      <div className="lv-right">
        <MyFigures game={game} enemyId={opp ? opp.championId : null} />
        {found.failed ? null : <SkillOrderCard data={data} />}
        {data ? <SituationalCard data={data} explained={found.reasons} /> : null}
      </div>
    </div>
  );
}
