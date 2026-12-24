// The build of the champion page: what it is for (opponent and role, changeable), the build and
// the rune guide once worked out, and the player's own runes and spells in champion select.
import type { Role } from '../../../core/data/types.ts';
import type { RuneGuide } from '../../../core/engine/runes.ts';
import type { Build } from '../../../core/engine/types.ts';
import { useService, useStore } from '../../../shared/hooks/services.tsx';
import { useAsync } from '../../../shared/hooks/useAsync.ts';
import { useGameData } from '../../database/index.ts';
import { ClientService } from '../../client/index.ts';
import { MatchHistoryService } from '../../matchHistory/index.ts';
import { SettingsService } from '../../settings/index.ts';
import { BuildService, type BuildTarget } from '../BuildService.ts';
import { buildQuery, pageTarget } from '../pageTarget.ts';

export function useChampionBuild(championId: string, positions: Role[]) {
  const service = useService(BuildService);
  const { version } = useGameData();
  const { target } = useStore(service.store);
  const client = useStore(useService(ClientService).store);
  const history = useService(MatchHistoryService);
  const { history: recorded } = useStore(history.store);
  const { pool } = useStore(useService(SettingsService).store).settings;
  const choice = pageTarget(target, championId, positions);
  const query = buildQuery({ ...choice, championId });
  const connected = client.lcu.connected;
  const { value } = useAsync<{ build: Build; guide: RuneGuide }>(async () => {
    const build = await service.build(query);
    const keystones = build.runes ? [build.runes.selectedPerkIds[0]] : [];
    const enemies = query.enemyId ? [{ championId: query.enemyId, role: query.role }] : [];
    return { build, guide: service.runes({ keystones, enemies }) };
  }, [query, connected, recorded.length, pool, version]);
  const draft = connected ? client.draft : null;
  const me = draft?.myTeam.find((m) => m.isMe);
  const ready = value && value.build.championId === championId ? value : null;
  return {
    choice,
    choose: (patch: Partial<BuildTarget>) => service.setTarget({ ...choice, ...patch }),
    build: ready?.build ?? null,
    guide: ready?.guide ?? null,
    connected,
    inChampSelect: !!draft,
    current: draft && me ? { runes: draft.myRunes, spells: me.spells || null } : null,
    learned: history.learnFrom(),
  };
}
