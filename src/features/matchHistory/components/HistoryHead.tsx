// The head of the screen: its name, the account's rank, the views and the full download.
import type { ReactNode } from 'react';
import { useService, useStore } from '../../../shared/hooks/services.tsx';
import { useT } from '../../../shared/i18n/useT.ts';
import { DownloadIcon } from '../../../shared/ui/icons.tsx';
import { AccountService } from '../../account/index.ts';
import { ClientService } from '../../client/index.ts';
import { headlineRank } from '../historyText.ts';
import { MatchHistoryService } from '../MatchHistoryService.ts';

export function HistoryHead({ tabs }: { tabs: ReactNode }) {
  const t = useT();
  const service = useService(MatchHistoryService);
  const { matches } = useStore(service.store);
  const { profile } = useStore(useService(AccountService).store);
  const connected = useStore(useService(ClientService).store).lcu.connected;
  const rank = profile ? headlineRank(profile.ranks, t) : null;
  // Without the client this is the account last played on this computer, as saved.
  const note = matches.syncing ? t('history.syncing') : profile && !connected ? t('history.lastPlayed') : null;
  return (
    <header className="hs-head">
      <h1>{t('history.title')}</h1>
      {rank ? (
        <div className="hs-who">
          <span title={rank.detail ?? undefined}>{rank.text}</span>
          {note ? <span className="hs-note" role="status" title={connected ? undefined : t('history.lastPlayedHint')}>{note}</span> : null}
        </div>
      ) : null}
      {tabs}
      <button type="button" className="btn ghost hs-sync" disabled={!connected || matches.syncing}
        title={connected ? t('history.syncHint') : t('history.needClient')} onClick={() => { void service.refresh({ deep: true }); }}>
        <DownloadIcon />{t('history.sync')}
      </button>
    </header>
  );
}
