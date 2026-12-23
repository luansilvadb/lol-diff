// What takes a screen's place when drawing it failed; on a step of a match the bar stays, so the
// other steps remain within reach. The technical message stays on hover, for whoever reports the
// failure.
import { errorMessage } from '../platform/index.ts';
import { useT } from '../shared/i18n/useT.ts';
import { EmptyScreen } from '../shared/ui/EmptyScreen.tsx';
import { ErrorBoundary } from '../shared/ui/ErrorBoundary.tsx';
import { StageBar } from '../shared/ui/StageBar.tsx';
import { StageEmpty } from '../shared/ui/StageEmpty.tsx';

export function ScreenError({ error, retry, stage }: { error: unknown; retry: () => void; stage: boolean }) {
  const t = useT();
  // The bar may be what failed: the notice then shows without it, instead of failing with it.
  const bar = stage ? <ErrorBoundary resetKey={null}><StageBar /></ErrorBoundary> : null;
  return (
    <EmptyScreen bar={bar}>
      <div role="alert" title={errorMessage(error)}>
        <StageEmpty title={t('app.viewFailed')} hint={t('app.viewFailedHint')}>
          <button type="button" className="btn primary" onClick={retry}>{t('common.retry')}</button>
        </StageEmpty>
      </div>
    </EmptyScreen>
  );
}
