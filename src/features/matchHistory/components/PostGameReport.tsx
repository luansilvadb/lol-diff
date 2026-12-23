// What a finished match looks like, whether it is the latest one or one opened from History: the
// result over the champion's art, the charts beside the purchases, and both teams under them.
// Each part comes in after the one above it.
import { useRef } from 'react';
import type { HistoryEntry } from '../../../core/history/types.ts';
import { useEntrance } from '../../../shared/hooks/useEntrance.ts';
import type { GoldViews } from '../goldViews.ts';
import { MatchMinutes } from '../matchClock.ts';
import type { PostGame } from '../postGameModel.ts';
import { PostGameArt } from './PostGameArt.tsx';
import { PostGameBuys } from './PostGameBuys.tsx';
import { PostGameChart } from './PostGameChart.tsx';
import { PostGameHead } from './PostGameHead.tsx';
import { PostGameTeam } from './PostGameTeam.tsx';

interface Props {
  match: PostGame;
  views: GoldViews;
  // Whether the damage of the ten players is known.
  damage: boolean;
  record: HistoryEntry | null;
  // Whether the rest is still expected: its places are then held.
  waiting: boolean;
}

export function PostGameReport({ match, views, damage, record, waiting }: Props) {
  const middle = useRef<HTMLDivElement>(null);
  const teams = useRef<HTMLDivElement>(null);
  useEntrance(middle, null, { delay: 0.12 });
  useEntrance(teams, null, { delay: 0.2 });
  return (
    // The player sheet opened from a row needs the length of the match.
    <MatchMinutes.Provider value={match.duration / 60}>
      <PostGameArt champ={match.champ} />
      <PostGameHead match={match} waiting={waiting} />
      <div ref={middle} className="pg-middle">
        <PostGameChart views={views} teams={match.teams} damage={damage} waiting={waiting} />
        <PostGameBuys record={record} />
      </div>
      <div ref={teams} className="pg-teams">{match.teams.map((team) => <PostGameTeam key={String(team.ally)} team={team} waiting={waiting} />)}</div>
    </MatchMinutes.Provider>
  );
}
