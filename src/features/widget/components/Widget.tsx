// The in-game widget: next item, build progress, next skill and the lane opponent's items,
// refreshed from the live match. Its move button (caught by Rust, as clicks pass through to the
// game) toggles move mode, in which it can be dragged anywhere (by Rust, which follows the
// cursor) and resized with its slider.
import { useRef, type CSSProperties } from 'react';
import { useT } from '../../../shared/i18n/useT.ts';
import { cx } from '../../../shared/lib/format.ts';
import { useMaybeGameData } from '../../database/index.ts';
import { useJustReady } from '../hooks/useJustReady.ts';
import { useWindowFit } from '../hooks/useWindowFit.ts';
import { purchaseView, readyToBuy } from '../purchaseView.ts';
import type { WidgetUpdate } from '../types.ts';
import { MoveButton } from './MoveButton.tsx';
import { WidgetBody } from './WidgetBody.tsx';
import { WidgetSize } from './WidgetSize.tsx';

export function Widget({ update }: { update: WidgetUpdate }) {
  const t = useT();
  const data = useMaybeGameData();
  const ref = useRef<HTMLDivElement>(null);
  const controls = useRef<HTMLDivElement>(null);
  const moveButton = useRef<HTMLSpanElement>(null);
  const { state, game, model } = update;
  const match = game && model && data ? { game, model, data } : null;
  const fresh = useJustReady(!!match && readyToBuy(purchaseView(match.data, match.game, match.model)));
  useWindowFit(ref, controls, moveButton);

  // The background takes the chosen opacity; the content stays solid (overlay.css).
  const style = { '--w-alpha': state.opacity || 0.92 } as CSSProperties;
  const move = <MoveButton ref={moveButton} on={state.moveMode} />;
  return (
    <div id="widget" ref={ref} className={cx('widget', state.moveMode && 'move', fresh && 'fresh')} style={style}>
      {match ? <WidgetBody game={match.game} model={match.model} move={move} /> : (
        <>
          <strong className="w-app">{t('app.name')}</strong>
          <div className="w-foot"><span>{t('overlay.preview')}</span><span className="spacer" />{move}</div>
        </>
      )}
      {state.moveMode ? <p className="w-hint">{t('overlay.moveHint')}</p> : null}
      {state.moveMode ? <div ref={controls}><WidgetSize scale={update.overlay.scale || 1} /></div> : null}
    </div>
  );
}
