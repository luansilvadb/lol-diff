// What takes a screen's place when drawing it failed. The technical message stays on hover, for
// whoever reports the failure.
import { errorMessage } from '../platform/index.ts';
import { useT } from '../shared/i18n/useT.ts';
import { StageEmpty } from '../shared/ui/StageEmpty.tsx';

export function ScreenError({ error, retry }: { error: unknown; retry: () => void }) {
  const t = useT();
  return (
    <div role="alert" title={errorMessage(error)}>
      <StageEmpty title={t('app.viewFailed')} hint={t('app.viewFailedHint')}>
        <button type="button" className="btn primary" onClick={retry}>{t('common.retry')}</button>
      </StageEmpty>
    </div>
  );
}
