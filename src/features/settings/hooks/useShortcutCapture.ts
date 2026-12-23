// Listens for the new shortcut while the player is choosing it.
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
  const listening = hint !== null;

  useEffect(() => {
    if (!listening) return undefined;
    const listen = (e: KeyboardEvent) => {
      e.preventDefault();
      e.stopPropagation();
      const capture = readShortcut(e);
      if (capture.kind === 'wait') return;
      if (capture.kind === 'needsModifier' || capture.kind === 'unsupported') { setHint(capture.kind); return; }
      swallowRelease(e.code);
      setHint(null);
      if (capture.kind === 'done') done.current(capture.accelerator);
    };
    window.addEventListener('keydown', listen, true);
    return () => window.removeEventListener('keydown', listen, true);
  }, [listening]);

  return { listening, hint, toggle: () => setHint((h) => (h === null ? 'press' : null)) };
}
