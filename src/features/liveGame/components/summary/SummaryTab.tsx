// The match at a glance: what to buy, what to level, who the lane opponent is, both teams lane
// by lane and the gold lead.
import type { PlayingGame } from '../../../../core/live/types.ts';
import type { LiveData } from '../../types.ts';
import { LaneTable } from './LaneTable.tsx';
import { LeadCard } from './LeadCard.tsx';
import { OpponentCard } from './OpponentCard.tsx';
import { SkillTile } from './SkillTile.tsx';
import { SuggestionCard } from './SuggestionCard.tsx';

export function SummaryTab({ game, data, onOpponent }: { game: PlayingGame; data: LiveData; onOpponent: () => void }) {
  return (
    <>
      <div className="lv-top">
        <SuggestionCard game={game} data={data} />
        <div className="lv-right">
          <SkillTile next={data.nextSkill} game={game} />
          <OpponentCard game={game} data={data} onOpen={onOpponent} />
        </div>
      </div>
      <div className="lv-bottom">
        <LaneTable game={game} />
        <LeadCard game={game} />
      </div>
    </>
  );
}
