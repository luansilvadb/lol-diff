// The History section.
import { useService, useStore } from '../../../shared/hooks/services.tsx';
import { Navigator } from '../../../shared/lib/Navigator.ts';
import { HistoryScreen } from '../components/HistoryScreen.tsx';

export function HistoryView() {
  const route = useStore(useService(Navigator).store);
  // Asking for History while it is open (from the player sheet) must read the view memory again.
  return <HistoryScreen key={route.params.at ?? ''} />;
}
