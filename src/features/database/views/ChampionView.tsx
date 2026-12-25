// The champion page of one champion: the sheet, once the engine has answered for it.
import { useChampionBuild } from '../../builds/index.ts';
import { ChampionSheet } from '../components/ChampionSheet.tsx';
import { useGameData } from '../hooks/useGameData.ts';
import type { UiChampion } from '../types.ts';

function Page({ champion, atBuild }: { champion: UiChampion; atBuild: boolean }) {
  const page = useChampionBuild(champion.id, champion.positions);
  return page.answered ? <ChampionSheet champion={champion} page={page} atBuild={atBuild} /> : null;
}

// atBuild: opened through the build route, so the page starts at the build.
export function ChampionView({ id, atBuild = false }: { id: string; atBuild?: boolean }) {
  const champion = useGameData().champ(id);
  if (!champion) return null;
  // One page per champion: nothing of the previous one is left in it.
  return <Page key={champion.id} champion={champion} atBuild={atBuild} />;
}
