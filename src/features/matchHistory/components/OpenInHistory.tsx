// Takes the player to this match in History, or to the list while the client does not have it yet.
import { useT } from '../../../shared/i18n/useT.ts';
import { useOpenHistory } from '../hooks/useOpenHistory.ts';

export function OpenInHistory({ gameId }: { gameId: number | null }) {
  const t = useT();
  const openHistory = useOpenHistory();
  const open = () => openHistory({ tab: 'matches', match: gameId === null ? null : String(gameId) });
  return <button type="button" className="btn small ghost" onClick={open}>{t('postgame.openHistory')}</button>;
}
