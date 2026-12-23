// True for a few seconds after something becomes affordable, so the widget can mark the moment
// and catch the eye mid-fight.
import { useEffect, useRef, useState } from 'react';

const HIGHLIGHT_MS = 3600;

export function useJustReady(ready: boolean): boolean {
  const [fresh, setFresh] = useState(false);
  const was = useRef(false);

  useEffect(() => {
    if (ready && !was.current) setFresh(true);
    if (!ready) setFresh(false);
    was.current = ready;
  }, [ready]);

  useEffect(() => {
    if (!fresh) return;
    const timer = setTimeout(() => setFresh(false), HIGHLIGHT_MS);
    return () => clearTimeout(timer);
  }, [fresh]);

  return fresh;
}
