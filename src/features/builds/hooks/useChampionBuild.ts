// The champion page: what its build is for (opponent and role, changeable), the matchups, the
// build and the rune guide once worked out, and the player's own runes and spells in champion
// select.
import type { Role } from '../../../core/data/types.ts';
import type { ChampionAnswer } from '../../../core/recommendation/generatedTypes.ts';
import { useService, useStore } from '../../../shared/hooks/services.tsx';
import { useGameData } from '../../database/index.ts';
import { ClientService } from '../../client/index.ts';
import { MatchHistoryService } from '../../matchHistory/index.ts';
import { SettingsService } from '../../settings/index.ts';
import { BuildService, type BuildTarget } from '../BuildService.ts';
import { EngineService } from '../EngineService.ts';
import { buildQuery, pageTarget } from '../pageTarget.ts';
import { steady } from '../steady.ts';
import { useEngine } from './useEngine.ts';

export function useChampionBuild(championId: string, positions: Role[]) {
  const service = useService(BuildService);
  const engine = useService(EngineService);
  useGameData();
  const { target } = useStore(service.store);
  const client = useStore(useService(ClientService).store);
  const history = useService(MatchHistoryService);
  useStore(history.store);
  useStore(useService(SettingsService).store);
  const choice = pageTarget(target, championId, positions);
  const query = buildQuery({ ...choice, championId });
  const { value, error } = useEngine<ChampionAnswer>({
    key: `champion ${engine.depends()} ${JSON.stringify(query)}`,
    ask: async (publish, last) => {
      const kept = last?.kit?.build.championId === championId ? last.kit : null;
      const answer = await engine.champion(query, (partial) => publish(steady(partial, kept)));
      if (!answer.kitError) return answer;
      console.error('[engine]', answer.kitError);
      // A build that cannot be worked out leaves the one of the same champion on screen.
      return { ...answer, kit: kept };
    },
  });
  const connected = client.lcu.connected;
  const draft = connected ? client.draft : null;
  const me = draft?.myTeam.find((m) => m.isMe);
  const kit = value?.kit?.build.championId === championId ? value.kit : null;
  return {
    // False until the engine has answered.
    answered: !!value,
    error,
    matchups: value?.matchups ?? { strong: [], weak: [] },
    choice,
    choose: (patch: Partial<BuildTarget>) => service.setTarget({ ...choice, ...patch }),
    build: kit?.build ?? null,
    guide: kit?.guide ?? null,
    // What the items answer, for whoever asks why.
    question: value?.items.question ?? null,
    connected,
    inChampSelect: !!draft,
    current: draft && me ? { runes: draft.myRunes, spells: me.spells || null } : null,
    learned: history.learnFrom(),
  };
}
