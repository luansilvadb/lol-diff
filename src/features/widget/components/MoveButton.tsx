// The widget's move button: a picture only. Rust catches the press on its rectangle (clicks
// pass through to the game), so a click handler here would toggle move mode twice.
import type { Ref } from 'react';
import { useT } from '../../../shared/i18n/useT.ts';

export function MoveButton({ ref, on = false }: { ref?: Ref<HTMLSpanElement>; on?: boolean }) {
  const t = useT();
  return (
    <span ref={ref} className={`w-move ${on ? 'on' : ''}`} title={t('overlay.moveButton')}>
      <svg viewBox="0 0 24 24" aria-hidden="true">
        <path d="M12 3v18M3 12h18M9.5 5.5 12 3l2.5 2.5M9.5 18.5 12 21l2.5-2.5M5.5 9.5 3 12l2.5 2.5M18.5 9.5 21 12l-2.5 2.5"
          fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round" />
      </svg>
    </span>
  );
}
