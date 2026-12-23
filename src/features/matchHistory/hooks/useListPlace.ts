// Keeps the list where it was: its scroll position survives opening a match or another section,
// and the row the player came back from gets the focus again (the chosen tab, when the filters
// hide that row).
import { useCallback, useRef } from 'react';
import { ViewMemory } from '../../../shared/lib/Navigator.ts';
import { useService } from '../../../shared/hooks/services.tsx';

export function useListPlace(key: string, focusId: string | null) {
  const memory = useService(ViewMemory);
  const node = useRef<HTMLDivElement | null>(null);
  const ref = useCallback((el: HTMLDivElement | null) => {
    node.current = el;
    if (!el) return;
    el.scrollTop = memory.get(key, 0);
    if (focusId) {
      const row = el.querySelector<HTMLElement>(`[data-id="${focusId}"]`);
      (row ?? document.querySelector<HTMLElement>('.hs-tabs [aria-selected="true"]'))?.focus({ preventScroll: true });
    }
    // Only when the list appears: a later render must not move it.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);
  const onScroll = () => { if (node.current) memory.set(key, node.current.scrollTop); };
  const toTop = () => { if (node.current) node.current.scrollTop = 0; };
  return { ref, onScroll, toTop };
}
