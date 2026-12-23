// When the app changes screens by itself. Champion select and the start of a match open their
// screen from anywhere (the two Settings options); the other steps only move someone who is on
// the previous one, so History, the Library and Settings are not taken away from the player.
import { inChampSelect, isLoading, type MatchSignals, type Stage } from './stages.ts';

export interface AutoNavSettings { autoOpenDraft: boolean; autoOpenLive: boolean }

export interface Seen {
  champSelect: boolean;
  loading: boolean;
  playing: boolean;
  // A real match has given data and has not ended yet.
  realMatch: boolean;
}

// Phases in which a match that stopped giving data is still running.
const STILL_IN_MATCH = ['GameStart', 'InProgress', 'Reconnect'];

const NOTHING: Seen = { champSelect: false, loading: false, playing: false, realMatch: false };

// `seen` is what the previous call returned (null at launch), `view` the screen shown now.
export function followMatch(seen: Seen | null, signals: MatchSignals, view: string, settings: AutoNavSettings): { seen: Seen; go: Stage | null } {
  const before = seen ?? NOTHING;
  const champSelect = inChampSelect(signals);
  const loading = isLoading(signals);
  const realPlaying = signals.playing && !signals.demo;
  const ended = before.realMatch && !realPlaying && !STILL_IN_MATCH.includes(signals.phase);
  const next: Seen = { champSelect, loading, playing: signals.playing, realMatch: realPlaying || (before.realMatch && !ended) };

  const target = (): Stage | null => {
    if (settings.autoOpenLive) {
      if (next.playing && !before.playing) return 'live';
      if (next.loading && !before.loading && (view === 'draft' || !seen)) return 'loading';
      if (ended && view === 'live') return 'postgame';
    }
    return settings.autoOpenDraft && champSelect && !before.champSelect ? 'draft' : null;
  };
  const go = target();
  return { seen: next, go: go === view ? null : go };
}
