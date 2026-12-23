// Moves between the match's screens as it goes: the rules are in core/navigation/autoNavigation.
import { useEffect, useRef } from 'react';
import { followMatch, type Seen } from '../core/navigation/autoNavigation.ts';
import { useService, useStore } from '../shared/hooks/services.tsx';
import { Navigator } from '../shared/lib/Navigator.ts';
import { SettingsService } from '../features/settings/index.ts';
import { useMatchSignals } from './useMatchSignals.ts';

export function useAutoNavigation() {
  const nav = useService(Navigator);
  const { phase, supported, draft, playing, demo } = useMatchSignals();
  const { autoOpenDraft, autoOpenLive } = useStore(useService(SettingsService).store).settings;
  const seen = useRef<Seen | null>(null);
  useEffect(() => {
    const next = followMatch(seen.current, { phase, supported, draft, playing, demo }, nav.current.name, { autoOpenDraft, autoOpenLive });
    seen.current = next.seen;
    if (next.go) nav.navigate(next.go);
  }, [phase, supported, draft, playing, demo, autoOpenDraft, autoOpenLive, nav]);
}
