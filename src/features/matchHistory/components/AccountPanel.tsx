// The account the history belongs to: name, level, ranks and when it was last downloaded.
import { useService, useStore } from '../../../shared/hooks/services.tsx';
import { fmtDate } from '../../../shared/lib/format.ts';
import { useT, useTranslator } from '../../../shared/i18n/useT.ts';
import { RankBadge } from '../../../shared/ui/RankBadge.tsx';
import { AccountService } from '../../account/index.ts';
import { ClientService } from '../../client/index.ts';
import { MatchHistoryService } from '../MatchHistoryService.ts';
import { ProfileIcon } from './ProfileIcon.tsx';

export function AccountPanel() {
  const t = useT();
  const { locale } = useTranslator();
  const { matches: m } = useStore(useService(MatchHistoryService).store);
  const { profile: p } = useStore(useService(AccountService).store);
  const connected = useStore(useService(ClientService).store).lcu.connected;
  if (!p) return null;
  const sync = m.syncing ? t('history.syncing') : m.lastSync ? t('history.lastSync', { date: fmtDate(Date.parse(m.lastSync), locale), n: m.games.length }) : t('history.neverSynced');
  return (
    <section className="sup hs-box hs-account" aria-label={t('history.account')}>
      <ProfileIcon id={p.icon} size="lg" />
      <div className="hs-account-text">
        <h2>{p.gameName || '—'}<span>{p.tagLine ? ` #${p.tagLine}` : ''}</span></h2>
        <p className="hs-soft">
          {[p.level ? t('player.accountLevel', { n: p.level }) : null, connected ? null : t('history.lastPlayed')].filter(Boolean).join(', ')}
        </p>
        {(['solo', 'flex'] as const).map((q) => (p.ranks?.[q] ? (
          <p key={q} className="hs-rank-line"><span className="hs-soft">{t(`queue.${q}`)}</span><RankBadge rank={p.ranks[q]} /></p>
        ) : null))}
        <p className="hs-soft">{sync}</p>
      </div>
    </section>
  );
}
