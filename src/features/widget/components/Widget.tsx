// The in-game widget: next item, build progress, next skill and the lane opponent's items,
// refreshed from the live match. Its move button (caught by Rust, as clicks pass through to the
// game) toggles move mode, in which it can be dragged anywhere (by Rust, which follows the
// cursor) and resized with its slider.
import { useEffect, useRef } from 'react';
import { widgetWindow } from '../../../platform/index.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { useMaybeGameData } from '../../database/index.ts';
import { needsStarters } from '../../liveGame/index.ts';
import type { WidgetUpdate } from '../types.ts';
import { canAfford, WidgetNext } from './WidgetNext.tsx';
import { WidgetDetails } from './WidgetDetails.tsx';
import { WidgetSize } from './WidgetSize.tsx';

export function Widget({ update }: { update: WidgetUpdate }) {
  const t = useT();
  const data = useMaybeGameData();
  const ref = useRef<HTMLDivElement>(null);
  const controls = useRef<HTMLDivElement>(null);
  const moveButton = useRef<HTMLSpanElement>(null);
  const couldAfford = useRef(false);
  const { state, game, model } = update;
  const ready = !!(game && model && data);
  const affordable = ready ? canAfford(data, game, model) : false;

  // Pulse once when the next purchase becomes affordable, so it catches the eye mid-fight.
  useEffect(() => {
    const el = ref.current;
    if (el && affordable && !couldAfford.current) {
      el.classList.remove('pulse');
      void el.offsetWidth;
      el.classList.add('pulse');
    }
    couldAfford.current = affordable;
  }, [affordable]);

  // The window is only as tall as the widget; everything above the controls drags it.
  useEffect(() => {
    requestAnimationFrame(() => {
      if (!ref.current) return;
      const height = ref.current.offsetHeight + 12;
      const b = moveButton.current?.getBoundingClientRect();
      const button: [number, number, number, number] = b ? [b.left, b.top, b.width, b.height] : [0, 0, 0, 0];
      void widgetWindow.resize(height, controls.current ? controls.current.getBoundingClientRect().top : height, button);
    });
  });

  const hint = state.moveMode ? <div className="w-hint">{t('overlay.moveHint')}</div> : null;
  // No click handler: Rust catches the press in both modes (a second handler would toggle twice).
  const move = <span ref={moveButton} className={`w-move ${state.moveMode ? 'on' : ''}`} title={t('overlay.moveButton')}>✥</span>;
  return (
    <div id="widget" ref={ref} className={`widget ${state.moveMode ? 'move' : ''}`} style={{ opacity: state.opacity || 0.92 }}>
      {ready ? (
        <>
          <div className="w-head">
            <span>{t(needsStarters(data, game) ? 'live.starters' : 'live.nextItem')}</span>
            <div className="spacer" />
            <span className="gold-text">{t('common.gold', { n: game.me.gold })}</span>
            {move}
          </div>
          <WidgetNext game={game} model={model} />
          <WidgetDetails game={game} model={model} />
        </>
      ) : (
        <><div className="w-head">{t('app.name')}<div className="spacer" />{move}</div><div className="w-muted">{t('overlay.preview')}</div></>
      )}
      {hint}
      {state.moveMode ? <div ref={controls}><WidgetSize scale={update.overlay.scale || 1} /></div> : null}
    </div>
  );
}
