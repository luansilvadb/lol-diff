// A match opened from History, drawn as the post-game screen draws the latest one: result,
// figures, gold, purchases and both teams.
import { useEffect, useRef } from 'react';
import { useService, useStore } from '../../../shared/hooks/services.tsx';
import { useT } from '../../../shared/i18n/useT.ts';
import { StageEmpty } from '../../../shared/ui/StageEmpty.tsx';
import { AccountService } from '../../account/index.ts';
import { ClientService } from '../../client/index.ts';
import type { FoundMatch } from '../chosenMatch.ts';
import { goldViews } from '../goldViews.ts';
import { useEscapeBack } from '../hooks/useEscapeBack.ts';
import { useGameDetails } from '../hooks/useGameDetails.ts';
import { MatchHistoryService } from '../MatchHistoryService.ts';
import { postGame } from '../postGameModel.ts';
import { PostGameReport } from './PostGameReport.tsx';
import { PostGameStatus, type Missing } from './PostGameStatus.tsx';

export function HistoryMatch({ found, onBack }: { found: FoundMatch; onBack: () => void }) {
  const t = useT();
  const service = useService(MatchHistoryService);
  const { matches } = useStore(service.store);
  const { profile } = useStore(useService(AccountService).store);
  const connected = useStore(useService(ClientService).store).lcu.connected;
  const { game, player, loading } = useGameDetails(found.game, profile?.puuid, connected, matches.lastSync);
  const match = postGame({ game, player, record: found.record });
  const back = useRef<HTMLButtonElement>(null);
  useEscapeBack(onBack);
  useEffect(() => {
    const button = back.current;
    const view = button?.closest('.view');
    if (view) view.scrollTop = 0;
    button?.focus({ preventScroll: true });
  }, []);

  const missing: Missing = !found.game ? 'unlisted' : loading ? 'loading' : game?.full ? null : 'partial';
  const waiting = missing === 'loading';
  return (
    <div className="pg-screen hs-detail">
      <div className="hs-detail-bar">
        <button ref={back} type="button" className="btn small ghost back" onClick={onBack}>
          <svg aria-hidden="true" width="14" height="14" viewBox="0 0 14 14" fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round"><path d="M9 2.5 4.5 7 9 11.5" /></svg>
          {t('history.back')}
        </button>
        <PostGameStatus missing={missing} connected={connected} syncing={matches.syncing} onSync={() => { void service.refresh(); }} />
        {found.record ? <span className="hs-soft hs-recorded">{t('history.recordedHint')}</span> : null}
      </div>
      {match ? (
        <PostGameReport match={match} views={goldViews(game, player, found.record)} damage={!!game?.full} record={found.record} waiting={waiting} />
      ) : <StageEmpty title={t('history.noDetail')} />}
    </div>
  );
}
