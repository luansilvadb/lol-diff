// A dialog's focus: it starts on the element marked for it, Tab goes round inside the dialog and,
// when the dialog closes, the focus returns to what opened it.
import { useEffect, useRef } from 'react';

const FOCUSABLE = 'button:not(:disabled), a[href], input, select, [tabindex="0"]';

export function useDialogFocus<T extends HTMLElement>(opener: HTMLElement | null) {
  const ref = useRef<T>(null);
  useEffect(() => {
    const box = ref.current;
    if (!box) return undefined;
    box.querySelector<HTMLElement>('[data-autofocus]')?.focus();
    const trap = (e: KeyboardEvent) => {
      if (e.key !== 'Tab') return;
      const items = [...box.querySelectorAll<HTMLElement>(FOCUSABLE)];
      const at = items.indexOf(document.activeElement as HTMLElement);
      if (at >= 0 && (e.shiftKey ? at > 0 : at < items.length - 1)) return;
      e.preventDefault();
      items[e.shiftKey ? items.length - 1 : 0]?.focus();
    };
    document.addEventListener('keydown', trap);
    return () => {
      document.removeEventListener('keydown', trap);
      // A live screen may have redrawn the opener away, and the body is nobody's focus.
      if (opener?.isConnected && opener !== document.body) opener.focus({ preventScroll: true });
    };
  }, [opener]);
  return ref;
}
