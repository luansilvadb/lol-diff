// Shows History at a given place, from another screen or from a player sheet over it.
import { useService } from '../../../shared/hooks/services.tsx';
import { Navigator, ViewMemory } from '../../../shared/lib/Navigator.ts';
import { showInHistory, type HistoryPlace } from '../showInHistory.ts';

export function useOpenHistory() {
  const nav = useService(Navigator);
  const memory = useService(ViewMemory);
  return (place: HistoryPlace) => {
    showInHistory(memory, nav, place);
    // Whatever asked for this is gone with its screen; an opened match focuses its own back button.
    if (!place.match) requestAnimationFrame(() => document.getElementById(`history-tab-${place.tab}`)?.focus({ preventScroll: true }));
  };
}
