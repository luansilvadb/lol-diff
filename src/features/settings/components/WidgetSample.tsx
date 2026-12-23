// The widget as a match shows it, built from the widget's own parts and styles. The whole
// Widget component is not used: it resizes the real widget window to what it renders.
import type { CSSProperties } from 'react';
import overlayCss from '../../../styles/overlay.css?inline';
import baseCss from '../../../styles/base.css?inline';
import rankCss from '../../../styles/rank-badge.css?inline';
import { WidgetBody } from '../../widget/index.ts';
import { useSampleMatch } from '../hooks/useSampleMatch.ts';
import { ShadowSurface } from './ShadowSurface.tsx';

// The widget window's order (app/overlay.tsx): the widget's own rules win.
const CSS = `${baseCss}\n${rankCss}\n${overlayCss}`;

export function WidgetSample({ scale, opacity }: { scale: number; opacity: number }) {
  const sample = useSampleMatch();
  if (!sample) return null;
  const { game, model } = sample;
  return (
    <ShadowSurface css={CSS} className="set-sample" style={{ '--sample-scale': scale } as CSSProperties}>
      <div className="widget" style={{ '--w-alpha': opacity } as CSSProperties}>
        <WidgetBody game={game} model={model} />
      </div>
    </ShadowSurface>
  );
}
