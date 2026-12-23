// Scrolls the page to the build once, as soon as it is ready to be seen.
import { useEffect, useRef } from 'react';

export function useScrollToBuild(ready: boolean) {
  const ref = useRef<HTMLDivElement>(null);
  const done = useRef(false);
  useEffect(() => {
    if (!ready || done.current) return undefined;
    // Next frame: after the view switch has put the page back at the top and it has its height.
    const frame = requestAnimationFrame(() => {
      done.current = true;
      ref.current?.scrollIntoView({ block: 'start' });
    });
    return () => cancelAnimationFrame(frame);
  }, [ready]);
  return ref;
}
