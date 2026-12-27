// The match at a glance: what to buy, what to level, who the lane opponent is, both teams lane
// by lane and the gold lead.
import type { TabProps } from '../../types.ts';
import { LaneTable } from './LaneTable.tsx';
import { LeadCard } from './LeadCard.tsx';
import { OpponentCard } from './OpponentCard.tsx';
import { SkillTile } from './SkillTile.tsx';
import { SuggestionCard } from './SuggestionCard.tsx';
import { SuggestionWait } from './SuggestionWait.tsx';

export function SummaryTab({ game, opp, data, found, onOpponent }: TabProps & { onOpponent: () => void }) {
  return (
    <>
      <div className="lv-top">
        {data ? <SuggestionCard game={game} data={data} found={found} /> : <SuggestionWait found={found} />}
        <div className="lv-right">
          <SkillTile next={data ? data.nextSkill : undefined} waiting={!data && !found.failed} game={game} />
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
