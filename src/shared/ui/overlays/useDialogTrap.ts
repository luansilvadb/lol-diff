// The modal's keyboard: the focus goes in when it opens, Tab goes round inside, Escape closes and,
// on closing, the focus returns to what opened it.
import { useEffect, useRef } from 'react';
import { trapStop } from './trapStop.ts';

const STOPS = 'a[href], button:not(:disabled), input:not(:disabled), select:not(:disabled), textarea:not(:disabled), summary, [tabindex]:not([tabindex="-1"])';

export function useDialogTrap(modal: object | null, close: () => void) {
  const box = useRef<HTMLDivElement>(null);
  const opener = useRef<HTMLElement | null>(null);
  const wasOpen = useRef(false);
  const open = !!modal;
  // Read while rendering: a field with autoFocus takes the focus before any effect runs.
  if (open && !wasOpen.current) opener.current = document.activeElement as HTMLElement | null;
  wasOpen.current = open;

  useEffect(() => {
    if (!open) return undefined;
    return () => {
      // A live screen may have redrawn the opener away, and the body is nobody's focus.
      const back = opener.current;
      if (back?.isConnected && back !== document.body) back.focus({ preventScroll: true });
    };
  }, [open]);

  useEffect(() => {
    const dialog = box.current;
    if (!modal || !dialog) return undefined;
    // Content that focuses something of its own keeps it.
    if (!dialog.contains(document.activeElement)) (dialog.querySelector<HTMLElement>('[data-autofocus]') ?? dialog).focus();
    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape') { close(); return; }
      // A content with a trap of its own has already moved the focus.
      if (e.key !== 'Tab' || e.defaultPrevented) return;
      const stops = [...dialog.querySelectorAll<HTMLElement>(STOPS)].filter((el) => el.getClientRects().length);
      const next = trapStop(stops.indexOf(document.activeElement as HTMLElement), stops.length, e.shiftKey);
      if (next === null) return;
      e.preventDefault();
      stops[next]?.focus();
    };
    document.addEventListener('keydown', onKey);
    return () => document.removeEventListener('keydown', onKey);
  }, [modal, close]);

  return box;
}
