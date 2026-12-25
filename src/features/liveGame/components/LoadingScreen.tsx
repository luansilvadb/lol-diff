// The loading screen, before the game reports any data: the player's lane in big letters over
// both champions' art, what to remember, and both teams lane by lane.
import type { RosterEntry } from '../../../core/lcu/types.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { useLoadingMatch } from '../hooks/useLoadingMatch.ts';
import { LaneBoard } from './LaneBoard.tsx';
import { LoadingHero } from './LoadingHero.tsx';
import { LoadingNotes } from './LoadingNotes.tsx';
import { VersusArt } from './VersusArt.tsx';

export function LoadingScreen({ roster, puuid }: { roster: RosterEntry[]; puuid: string | null }) {
  const t = useT();
  const match = useLoadingMatch(roster, puuid);
  if (!match) return null;
  const { me, opponent, lanes, notes, keystone, headlineTip } = match;
  return (
    <>
      <VersusArt mine={me?.championId ?? null} theirs={opponent?.championId ?? null} />
      <div className="ld-space" />
      <LoadingHero me={me} opponent={opponent} />
      {me ? <LoadingNotes notes={notes} tip={headlineTip} keystone={keystone} /> : <p className="ld-no-notes">{t('loading.noAccount')}</p>}
      <LaneBoard lanes={lanes} notes={notes} me={me} opponent={opponent} keystone={keystone} />
    </>
  );
}
