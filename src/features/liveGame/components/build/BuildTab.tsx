// Everything about the build: the buy order with its parts, the player's figures, the skill
// order and the situational items.
import { useT } from '../../../../shared/i18n/useT.ts';
import type { TabProps } from '../../types.ts';
import { BuyOrderCard } from './BuyOrderCard.tsx';
import { MyFigures } from './MyFigures.tsx';
import { SituationalCard } from './SituationalCard.tsx';
import { SkillOrderCard } from './SkillOrderCard.tsx';

export function BuildTab({ game, opp, data }: TabProps) {
  const t = useT();
  return (
    <div className="lv-build">
      {data ? <BuyOrderCard data={data} /> : <p className="sup lv-card lv-order">{t('build.failed')}</p>}
      <div className="lv-right">
        <MyFigures game={game} enemyId={opp ? opp.championId : null} />
        {data ? <SkillOrderCard data={data} /> : null}
        {data ? <SituationalCard data={data} /> : null}
      </div>
    </div>
  );
}
