// Points History at a given place and goes there. The saved filters are the player's own and are
// left alone: an opened match shows even when they hide it from the list.
import type { Navigator, ViewMemory } from '../../shared/lib/Navigator.ts';
import type { HistoryTab } from './types.ts';

export interface HistoryPlace { tab: HistoryTab; match?: string | null }

export function showInHistory(memory: ViewMemory, nav: Navigator, { tab, match = null }: HistoryPlace) {
  memory.set('history.tab', tab);
  memory.set('history.match', match);
  nav.navigate('history', { at: String(Date.now()) });
}
