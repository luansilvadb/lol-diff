// The widget over a still of the game, at the size and opacity chosen.
import { useT } from '../../../shared/i18n/useT.ts';
import { useMaybeGameData } from '../../database/index.ts';
import { ArtImage } from './ArtImage.tsx';
import { WidgetSample } from './WidgetSample.tsx';

export function WidgetScene({ enabled, scale, opacity }: { enabled: boolean; scale: number; opacity: number }) {
  const t = useT();
  const data = useMaybeGameData();
  let caption = t(enabled ? 'overlay.sampleReal' : 'overlay.sampleOff');
  if (enabled && !data) caption = t('overlay.sampleNoData');
  return (
    <section className="set-scene" aria-label={t('overlay.sample')}>
      <ArtImage championId="Zed" />
      {enabled && data ? <WidgetSample scale={scale} opacity={opacity} /> : null}
      <span className="set-caption">{caption}</span>
    </section>
  );
}
