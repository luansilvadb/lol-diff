// The build and rune guide for a champion in this draft; null while they are being worked out.
import type { RuneGuide } from '../../../core/engine/runes.ts';
import type { Build } from '../../../core/engine/types.ts';
import { useService, useStore } from '../../../shared/hooks/services.tsx';
import { useAsync } from '../../../shared/hooks/useAsync.ts';
import { BuildService } from '../../builds/index.ts';
import { useGameData } from '../../database/index.ts';
import { ClientService } from '../../client/index.ts';
import { MatchHistoryService } from '../../matchHistory/index.ts';
import { SettingsService } from '../../settings/index.ts';
import { championIds, draftGuideQuery } from '../draftModel.ts';
import type { DraftModel } from '../types.ts';

export function useFocusBuild(model: DraftModel, championId: string | null, opponent: string | null) {
  const builds = useService(BuildService);
  const { version } = useGameData();
  const { connected } = useStore(useService(ClientService).store).lcu;
  const { history } = useStore(useService(MatchHistoryService).store);
  const { settings } = useStore(useService(SettingsService).store);
  const query = championId ? { championId, enemyId: opponent, role: model.myRole, enemyIds: championIds(model.enemies) } : null;
  const { value } = useAsync<{ build: Build; guide: RuneGuide } | null>(async () => {
    if (!query) return null;
    const build = await builds.build(query);
    return { build, guide: builds.runes(draftGuideQuery(build, model, opponent)) };
  }, [query, connected, history.length, settings.pool, version]);
  return value && query && value.build.championId === query.championId ? value : null;
}
