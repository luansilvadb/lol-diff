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
import { foundOf, tuned, type Tuned } from '../tuning.ts';
import { useEngine } from './useEngine.ts';

// The build of another champion or lane goes at once, before the engine says a word.
function kitFor(answer: ChampionAnswer | undefined, { championId, role }: ReturnType<typeof buildQuery>) {
  const kit = answer?.kit;
  return kit?.build.championId === championId && (kit.build.role ?? null) === role ? kit : null;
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
  const { value, error, old } = useEngine<Tuned<ChampionAnswer>>({
    key: `champion ${engine.depends()} ${JSON.stringify(query)}`,
    failed: (answer) => answer.items.failed,
    ask: async (publish, last) => {
      const answer = await engine.champion(query, (partial) => publish(tuned(partial, last)));
      if (answer.kitError) console.error('[engine]', answer.kitError);
      return tuned(answer, last);
    },
  });
  const connected = client.lcu.connected;
  const draft = connected ? client.draft : null;
  const found = foundOf(value, error, old);
  const kit = found.failed ? null : kitFor(value, query);
  return {
    // False until the engine has said anything.
    answered: !!value || found.failed,
    matchups: value?.matchups ?? null,
    choice,
    choose: (patch: Partial<BuildTarget>) => service.setTarget({ ...choice, ...patch }),
    build: kit?.build ?? null,
    found: kit || found.failed ? found : foundOf(null),
    // What the items answer, for whoever asks why.
    question: value?.items.question ?? null,
    connected,
    inChampSelect: !!draft,
    current: ownSetup(draft),
    learned: history.learnFrom(),
  };
}
