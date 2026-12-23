// The widget when drawing it failed: one short line over the game, never a big notice. The move
// button stays (Rust catches the press on it), and the next update draws the widget again.
import { useRef, type CSSProperties } from 'react';
import { useT } from '../../../shared/i18n/useT.ts';
import { cx } from '../../../shared/lib/format.ts';
import { useWindowFit } from '../hooks/useWindowFit.ts';
import type { WidgetState } from '../types.ts';
import { MoveButton } from './MoveButton.tsx';

export function WidgetError({ state, error }: { state: WidgetState; error: unknown }) {
  const t = useT();
  const ref = useRef<HTMLDivElement>(null);
  const controls = useRef<HTMLDivElement>(null);
  const moveButton = useRef<HTMLSpanElement>(null);
  useWindowFit(ref, controls, moveButton);

  // Read defensively: a second error here would blank the window for good.
  const style = { '--w-alpha': state?.opacity || 0.92 } as CSSProperties;
  return (
    <div id="widget" ref={ref} className={cx('widget', state?.moveMode && 'move')} style={style}>
      <div className="w-foot" title={String(error)}>
        <span>{t('overlay.failed')}</span>
        <span className="spacer" />
        <MoveButton ref={moveButton} on={state?.moveMode} />
      </div>
    </div>
  );
}
