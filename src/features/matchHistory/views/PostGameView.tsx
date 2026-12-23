// Post-game: the most recent match (from the client, the app's record or both), or why there is
// none to show.
import { useService, useStore } from '../../../shared/hooks/services.tsx';
import { useT } from '../../../shared/i18n/useT.ts';
import { EmptyScreen } from '../../../shared/ui/EmptyScreen.tsx';
import { StageBar } from '../../../shared/ui/StageBar.tsx';
import { StageEmpty } from '../../../shared/ui/StageEmpty.tsx';
import { AccountService } from '../../account/index.ts';
import { ClientService } from '../../client/index.ts';
import { PostGameScreen } from '../components/PostGameScreen.tsx';
import { latestMatch } from '../latestMatch.ts';
import { MatchHistoryService } from '../MatchHistoryService.ts';

export function PostGameView() {
  const t = useT();
  const service = useService(MatchHistoryService);
  const { matches, history, ended } = useStore(service.store);
  const { profile } = useStore(useService(AccountService).store);
  const { phase, lcu } = useStore(useService(ClientService).store);
  const latest = latestMatch(matches.games, history, profile?.puuid, phase, Date.now(), ended);
  const { game, record, pending, noSummary } = latest;

  const note = () => {
    // Just ended and the app did not follow it: nothing of it to draw yet.
    if (pending && !record) {
      return (
        <StageEmpty title={t('postgame.pending')} hint={t(lcu.connected ? 'postgame.pendingHint' : 'player.offline')}>
          <button className="btn" disabled={!lcu.connected || matches.syncing} onClick={() => { void service.refresh(); }}>
            {t(matches.syncing ? 'history.syncing' : 'postgame.sync')}
          </button>
        </StageEmpty>
      );
    }
    if (noSummary) return <StageEmpty title={t('postgame.noSummary')} hint={t('postgame.noSummaryHint')} />;
    if (!game && !record) return <StageEmpty title={t('postgame.empty')} hint={t('postgame.emptyHint')} />;
    return null;
  };
  const nothing = note();
  if (nothing) return <EmptyScreen bar={<StageBar />}>{nothing}</EmptyScreen>;
  // Keyed: a newer match must not keep the previous one's chart choice or details.
  return <div className="pg-screen"><PostGameScreen key={String(game?.id ?? record?.id)} latest={latest} /></div>;
}
