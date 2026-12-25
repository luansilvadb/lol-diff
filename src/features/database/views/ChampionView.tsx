// The champion page of one champion.
import { useChampionBuild } from '../../builds/index.ts';
import { ChampionSheet } from '../components/ChampionSheet.tsx';
import { useGameData } from '../hooks/useGameData.ts';
import type { UiChampion } from '../types.ts';

function Page({ champion, atBuild }: { champion: UiChampion; atBuild: boolean }) {
  const page = useChampionBuild(champion.id, champion.positions);
  if (page.error) throw page.error;
  return <ChampionSheet champion={champion} page={page} atBuild={atBuild} />;
}

// atBuild: opened through the build route, so the page starts at the build.
export function ChampionView({ id, atBuild = false }: { id: string; atBuild?: boolean }) {
  const champion = useGameData().champ(id);
  if (!champion) return null;
  // One page per champion: nothing of the previous one is left in it.
  return <Page key={champion.id} champion={champion} atBuild={atBuild} />;
}
