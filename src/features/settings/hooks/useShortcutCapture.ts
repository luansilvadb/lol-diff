// Listens for the new shortcut while the player is choosing it. Esc, Tab and a click anywhere
// else give up.
import { useEffect, useRef, useState } from 'react';
import { readShortcut } from '../shortcut.ts';

export type CaptureHint = 'press' | 'needsModifier' | 'unsupported';

// The keys that end a capture are released afterwards: without this, letting go of Space or
// Enter would press the focused button and start listening again.
function swallowRelease(code: string) {
  const swallow = (e: KeyboardEvent) => {
    if (e.code !== code) return;
    e.preventDefault();
    window.removeEventListener('keyup', swallow, true);
  };
  window.addEventListener('keyup', swallow, true);
}

export function useShortcutCapture(onDone: (accelerator: string) => void) {
  const [hint, setHint] = useState<CaptureHint | null>(null);
  const done = useRef(onDone);
  done.current = onDone;
  // The button that starts and cancels: a click on it is not "elsewhere".
  const button = useRef<HTMLButtonElement>(null);
  const listening = hint !== null;

  useEffect(() => {
    if (!listening) return undefined;
    const listen = (e: KeyboardEvent) => {
      const capture = readShortcut(e);
      // Left alone, so the browser moves the focus.
      if (capture.kind === 'leave') { setHint(null); return; }
      e.preventDefault();
      e.stopPropagation();
      if (capture.kind === 'wait') return;
      if (capture.kind === 'needsModifier' || capture.kind === 'unsupported') { setHint(capture.kind); return; }
      swallowRelease(e.code);
      setHint(null);
      if (capture.kind === 'done') done.current(capture.accelerator);
    };
    const elsewhere = (e: PointerEvent) => { if (!button.current?.contains(e.target as Node)) setHint(null); };
    window.addEventListener('keydown', listen, true);
    window.addEventListener('pointerdown', elsewhere, true);
    return () => {
      window.removeEventListener('keydown', listen, true);
      window.removeEventListener('pointerdown', elsewhere, true);
    };
  }, [listening]);

  return { listening, hint, button, toggle: () => setHint((h) => (h === null ? 'press' : null)) };
}
