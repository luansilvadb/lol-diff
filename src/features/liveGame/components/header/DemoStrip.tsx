// Says the match on screen is made up, and ends it. It sits beside the stages, so it costs the
// screen no height.
import { useT } from '../../../../shared/i18n/useT.ts';

export function DemoStrip({ onStop }: { onStop: () => void }) {
  const t = useT();
  return (
    <div className="lv-demo" title={t('demo.bannerHint')}>
      <strong>{t('demo.banner')}</strong>
      <button type="button" className="btn small" onClick={onStop}>{t('demo.stop')}</button>
    </div>
  );
}
