// On the steps bar, what is still missing from the match and why; silent when nothing is.
import { useT } from '../../../shared/i18n/useT.ts';

// waiting: the client has not listed the match; unlisted: it is not going to; loading: the
// details are on their way; partial: they cannot be had now.
export type Missing = 'waiting' | 'unlisted' | 'loading' | 'partial' | null;

interface Props { missing: Missing; connected: boolean; syncing: boolean; onSync: () => void }

const TEXTS = {
  waiting: ['postgame.waiting', 'postgame.pending'],
  unlisted: ['postgame.unlisted', 'postgame.unlistedHint'],
  loading: ['postgame.loading', 'postgame.loading'],
  partial: ['postgame.partial', 'history.noDetail'],
} as const;

export function PostGameStatus({ missing, connected, syncing, onSync }: Props) {
  const t = useT();
  if (!missing) return null;
  const [text, hint] = TEXTS[missing];
  const offline = !connected && missing !== 'loading';
  return (
    <>
      <span className="pg-status" role="status" title={t(offline ? 'player.offline' : hint)}>{t(offline ? 'postgame.offline' : text)}</span>
      {missing !== 'loading' ? (
        <button type="button" className="btn small" disabled={!connected || syncing} onClick={onSync}>
          {t(syncing ? 'history.syncing' : 'postgame.sync')}
        </button>
      ) : null}
    </>
  );
}
