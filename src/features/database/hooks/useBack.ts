// The champion page's way back: where it leads and what it is called.
import { useService } from '../../../shared/hooks/services.tsx';
import { useT } from '../../../shared/i18n/useT.ts';
import { Navigator, ViewMemory } from '../../../shared/lib/Navigator.ts';
import { BuildService } from '../../builds/index.ts';
import { backTo, TRAIL_KEY, type Visit } from '../trail.ts';
import { useGameData } from './useGameData.ts';

const LABELS: Record<string, string> = {
  champions: 'library.title', items: 'library.title', draft: 'stage.draft', loading: 'stage.loading', live: 'stage.live',
  postgame: 'stage.postgame', history: 'nav.history', settings: 'nav.settings',
};

export function useBack() {
  const t = useT();
  const data = useGameData();
  const nav = useService(Navigator);
  const builds = useService(BuildService);
  const visit = backTo(useService(ViewMemory).get<Visit[]>(TRAIL_KEY, []));
  return {
    label: visit.championId ? data.champName(visit.championId) : t(LABELS[visit.name]),
    go: () => {
      // The page being returned to builds for what it did before.
      if (visit.target) builds.setTarget(visit.target);
      nav.navigate(visit.name, visit.params);
    },
  };
}
