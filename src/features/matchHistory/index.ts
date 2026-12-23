// Match history: recorded matches and the client's games, the History view, the player sheet
// (with the clock it needs) and the record chip the Draft and Match views reuse.
export { MatchHistoryService, type MatchesState, type PlayerSheetData } from './MatchHistoryService.ts';
export { HistoryView } from './views/HistoryView.tsx';
export { PostGameView } from './views/PostGameView.tsx';
export { RecordChip } from './components/RecordChip.tsx';
export { usePlayerSheet } from './hooks/usePlayerSheet.tsx';
export { MatchMinutes } from './matchClock.ts';
export type { SheetPlayer } from './types.ts';
