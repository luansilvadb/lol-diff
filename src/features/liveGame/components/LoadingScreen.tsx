// The loading screen, before the game reports any data: the player's lane in big letters over
// both champions' art, and both teams lane by lane.
import type { RosterEntry } from '../../../core/lcu/types.ts';
import { useLoadingMatch } from '../hooks/useLoadingMatch.ts';
import { LaneBoard } from './LaneBoard.tsx';
import { LoadingHero } from './LoadingHero.tsx';
import { VersusArt } from './VersusArt.tsx';

export function LoadingScreen({ roster, puuid }: { roster: RosterEntry[]; puuid: string | null }) {
  const match = useLoadingMatch(roster, puuid);
  if (!match) return null;
  const { me, opponent, lanes } = match;
  return (
    <>
      <VersusArt mine={me?.championId ?? null} theirs={opponent?.championId ?? null} />
      <div className="ld-space" />
      <LoadingHero me={me} opponent={opponent} />
      <LaneBoard lanes={lanes} me={me} />
    </>
  );
}
