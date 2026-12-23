// History with nothing to show: no account yet, the first download running or no games. Centred in
// the room left under the head.
import { useService, useStore } from '../../../shared/hooks/services.tsx';
import { useT } from '../../../shared/i18n/useT.ts';
import { StageEmpty } from '../../../shared/ui/StageEmpty.tsx';
import { AccountService } from '../../account/index.ts';
import { ClientService } from '../../client/index.ts';
import { MatchHistoryService } from '../MatchHistoryService.ts';

export function HistoryEmpty() {
  const t = useT();
  const { matches } = useStore(useService(MatchHistoryService).store);
  const { profile } = useStore(useService(AccountService).store);
  const connected = useStore(useService(ClientService).store).lcu.connected;
  const note = () => {
    if (!profile) return <StageEmpty title={t('history.noProfile')} hint={t('history.noProfileHint')} />;
    if (matches.syncing) return <StageEmpty title={t('history.syncing')} />;
    return <StageEmpty title={t('history.noGames')} hint={t(connected ? 'history.noGamesHint' : 'history.noGamesOffline')} />;
  };
  return <div className="empty-fill">{note()}</div>;
}
