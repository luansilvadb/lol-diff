// A discreet notice for modes the app does not follow; opening it tells which it does.
import { useT } from '../../../shared/i18n/useT.ts';

export function UnsupportedNotice() {
  const t = useT();
  return (
    <details className="draft-notice">
      <summary>{t('mode.unsupported')}</summary>
      <p>{t('mode.unsupportedHint')} {t('mode.unsupportedMore')}</p>
    </details>
  );
}
