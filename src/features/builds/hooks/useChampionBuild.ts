// The champion page: what its build is for (opponent and role, changeable), the matchups, the
// build once worked out, and the player's own runes and spells in champion
// select.
import type { Role } from '../../../core/data/types.ts';
import type { Draft } from '../../../core/lcu/types.ts';
import type { ChampionAnswer } from '../../../core/recommendation/generatedTypes.ts';
import { useService, useStore } from '../../../shared/hooks/services.tsx';
import { useGameData } from '../../database/index.ts';
import { ClientService } from '../../client/index.ts';
import { MatchHistoryService } from '../../matchHistory/index.ts';
import { SettingsService } from '../../settings/index.ts';
import { BuildService, type BuildTarget } from '../BuildService.ts';
import { EngineService } from '../EngineService.ts';
import { buildQuery, pageTarget } from '../pageTarget.ts';
import { useEngine } from './useEngine.ts';

// The build of another champion or lane goes at once, before the engine says a word.
function buildFor(answer: ChampionAnswer | undefined, { championId, role }: ReturnType<typeof buildQuery>) {
  const build = answer?.build;
  return build?.championId === championId && (build.role ?? null) === role ? build : null;
}

// The player's own runes and spells, there to compare in champion select.
function ownSetup(draft: Draft | null) {
  const me = draft?.myTeam.find((m) => m.isMe);
  return draft && me ? { runes: draft.myRunes, spells: me.spells || null } : null;
}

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
    ask: () => engine.champion(query),
  });
  const connected = client.lcu.connected;
  const draft = connected ? client.draft : null;
  const failed = !!error || !!value?.buildError;
  return {
    // False until the engine has said anything.
    answered: !!value || failed,
    matchups: value?.matchups ?? null,
    choice,
    choose: (patch: Partial<BuildTarget>) => service.setTarget({ ...choice, ...patch }),
    build: failed ? null : buildFor(value, query),
    failed,
    connected,
    inChampSelect: !!draft,
    current: ownSetup(draft),
    learned: history.learnFrom(),
  };
}
