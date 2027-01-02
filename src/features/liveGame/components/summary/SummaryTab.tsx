// The match at a glance: what to buy, what to level, who the lane opponent is, both teams lane
// by lane and the gold lead.
import { useT } from '../../../../shared/i18n/useT.ts';
import type { TabProps } from '../../types.ts';
import { LaneTable } from './LaneTable.tsx';
import { LeadCard } from './LeadCard.tsx';
import { OpponentCard } from './OpponentCard.tsx';
import { SkillTile } from './SkillTile.tsx';
import { SuggestionCard } from './SuggestionCard.tsx';

export function SummaryTab({ game, opp, data, onOpponent }: TabProps & { onOpponent: () => void }) {
  const t = useT();
  return (
    <>
      <div className="lv-top">
        {data ? <SuggestionCard game={game} data={data} /> : <p className="sup lv-card lv-pick" role="status">{t('build.failed')}</p>}
        <div className="lv-right">
          <SkillTile next={data?.nextSkill} game={game} />
          <OpponentCard game={game} opp={opp} onOpen={onOpponent} />
        </div>
      </div>
      <div className="lv-bottom">
        <LaneTable game={game} />
        <LeadCard game={game} />
      </div>
    </>
  );
}
