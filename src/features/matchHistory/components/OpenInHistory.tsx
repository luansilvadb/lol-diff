// Takes the player to this match in History: opened from the list, or, before the client lists
// it, to the matches the app recorded.
import { useT } from '../../../shared/i18n/useT.ts';
import { useOpenHistory } from '../hooks/useOpenHistory.ts';

export function OpenInHistory({ gameId }: { gameId: number | null }) {
  const t = useT();
  const openHistory = useOpenHistory();
  const open = () => openHistory(gameId === null ? { tab: 'learning' } : { tab: 'matches', match: String(gameId) });
  return <button type="button" className="btn small ghost" onClick={open}>{t('postgame.openHistory')}</button>;
}
