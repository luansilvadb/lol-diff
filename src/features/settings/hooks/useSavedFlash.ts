// The "Saved" note of the header: on for a moment after each change.
import { useCallback, useEffect, useRef, useState } from 'react';

const SHOWN_MS = 1600;

export function useSavedFlash() {
  const [saved, setSaved] = useState(false);
  const timer = useRef<ReturnType<typeof setTimeout>>(undefined);
  useEffect(() => () => clearTimeout(timer.current), []);
  const flash = useCallback(() => {
    clearTimeout(timer.current);
    setSaved(true);
    timer.current = setTimeout(() => setSaved(false), SHOWN_MS);
  }, []);
  return { saved, flash };
}
