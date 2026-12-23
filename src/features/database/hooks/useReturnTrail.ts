// Keeps the trail of screens behind the champion pages. Called once by the view switch, which
// is always mounted.
import { useEffect } from 'react';
import { useService } from '../../../shared/hooks/services.tsx';
import { Navigator, ViewMemory } from '../../../shared/lib/Navigator.ts';
import { BuildService } from '../../builds/index.ts';
import { departing, nextTrail, TRAIL_KEY, visitOf, type Visit } from '../trail.ts';

export function useReturnTrail() {
  const nav = useService(Navigator);
  const memory = useService(ViewMemory);
  const builds = useService(BuildService);
  useEffect(() => {
    let here: Visit = visitOf(nav.current, builds.store.get().target);
    return nav.store.subscribe(() => {
      const target = builds.store.get().target;
      const next = visitOf(nav.current, target);
      memory.set(TRAIL_KEY, nextTrail(memory.get<Visit[]>(TRAIL_KEY, []), departing(here, target), next));
      here = next;
    });
  }, [nav, memory, builds]);
}
