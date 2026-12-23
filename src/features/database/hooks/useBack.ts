// The champion page's way back: where it leads and what it is called.
import { useService } from '../../../shared/hooks/services.tsx';
import { useT } from '../../../shared/i18n/useT.ts';
import { Navigator, ViewMemory } from '../../../shared/lib/Navigator.ts';
import { BuildService } from '../../builds/index.ts';
import { BACK_LABELS, backTo, TRAIL_KEY, type Visit } from '../trail.ts';
import { useGameData } from './useGameData.ts';

export function useBack() {
  const t = useT();
  const data = useGameData();
  const nav = useService(Navigator);
  const builds = useService(BuildService);
  const visit = backTo(useService(ViewMemory).get<Visit[]>(TRAIL_KEY, []));
  return {
    label: visit.championId ? data.champName(visit.championId) : t(BACK_LABELS[visit.name]),
    go: () => {
      // The page being returned to builds for what it did before.
      if (visit.target) builds.setTarget(visit.target);
      nav.navigate(visit.name, visit.params);
    },
  };
}
