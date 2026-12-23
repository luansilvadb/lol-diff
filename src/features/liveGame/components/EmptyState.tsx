// No match running (or an unsupported mode): what the screen is for and the simulated match.
import { useT } from '../../../shared/i18n/useT.ts';
import { StageEmpty } from '../../../shared/ui/StageEmpty.tsx';

export function EmptyState({ unsupported, onDemo }: { unsupported: boolean; onDemo: () => void }) {
  const t = useT();
  return (
    <StageEmpty title={t(unsupported ? 'mode.unsupported' : 'live.noGame')} hint={t(unsupported ? 'mode.unsupportedHint' : 'live.noGameHint')}>
      <div className="demo-cta"><button className="btn primary" onClick={onDemo}>{t('demo.start')}</button><p className="muted small">{t('demo.startHint')}</p></div>
    </StageEmpty>
  );
}
