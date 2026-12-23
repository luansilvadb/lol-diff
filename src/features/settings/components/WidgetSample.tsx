// The widget as a match shows it, built from the widget's own parts and styles. The whole
// Widget component is not used: it resizes the real widget window to what it renders.
import type { CSSProperties } from 'react';
import overlayCss from '../../../styles/overlay.css?inline';
import baseCss from '../../../styles/base.css?inline';
import rankCss from '../../../styles/rank-badge.css?inline';
import { useT } from '../../../shared/i18n/useT.ts';
import { needsStarters } from '../../liveGame/index.ts';
import { WidgetDetails, WidgetNext } from '../../widget/index.ts';
import { useSampleMatch } from '../hooks/useSampleMatch.ts';
import { ShadowSurface } from './ShadowSurface.tsx';

// The widget window's order (app/overlay.tsx): the widget's own rules win.
const CSS = `${baseCss}\n${rankCss}\n${overlayCss}`;

export function WidgetSample({ scale, opacity }: { scale: number; opacity: number }) {
  const t = useT();
  const sample = useSampleMatch();
  if (!sample) return null;
  const { data, game, model } = sample;
  return (
    <ShadowSurface css={CSS} className="set-sample" style={{ '--sample-scale': scale } as CSSProperties}>
      <div className="widget" style={{ opacity }}>
        <div className="w-head">
          <span>{t(needsStarters(data, game) ? 'live.starters' : 'live.nextItem')}</span>
          <div className="spacer" />
          <span className="gold-text">{t('common.gold', { n: game.me.gold })}</span>
          <span className="w-move">✥</span>
        </div>
        <WidgetNext game={game} model={model} />
        <WidgetDetails game={game} model={model} />
      </div>
    </ShadowSurface>
  );
}
