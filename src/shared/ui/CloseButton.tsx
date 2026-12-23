// The cross that closes what floats over a screen.
import { useT } from '../i18n/useT.ts';

export function CloseButton({ onClick }: { onClick: () => void }) {
  const t = useT();
  return (
    <button type="button" className="btn small ghost close" aria-label={t('common.close')} onClick={onClick}>
      <svg aria-hidden="true" width="14" height="14" viewBox="0 0 14 14" fill="none" stroke="currentColor" strokeWidth="1.7" strokeLinecap="round">
        <path d="M2 2l10 10M12 2L2 12" />
      </svg>
    </button>
  );
}
