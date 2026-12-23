// What the screen derives from a draft: the lane opponent, the counter-picks, the champion in
// focus (or the one asked for) with its score and reasons, and the team notes.
import { useService, useStore } from '../../../shared/hooks/services.tsx';
import { BuildService } from '../../builds/index.ts';
import { useGameData } from '../../database/index.ts';
import { MatchHistoryService } from '../../matchHistory/index.ts';
import { SettingsService } from '../../settings/index.ts';
import { ChampSelectService } from '../ChampSelectService.ts';
import { counterQuery, opponentOf, previewOf, teamQuery } from '../draftModel.ts';
import { focusOf } from '../focus.ts';
import type { DraftModel } from '../types.ts';

export function useDraft(model: DraftModel, championId?: string) {
  const data = useGameData();
  const builds = useService(BuildService);
  const state = useStore(useService(ChampSelectService).store);
  // The history and pool change the recommendations too.
  useStore(useService(MatchHistoryService).store);
  useStore(useService(SettingsService).store);
  const opponent = opponentOf(data, model, state.opponent);
  const query = { ...counterQuery(model, opponent), limit: data.champions.length };
  const all = builds.counters(query);
  const me = model.allies.find((a) => a.isMe);
  const mine = me && data.champ(me.championId) ? me.championId : null;
  const focus = championId ?? focusOf(mine, previewOf(model, state.preview), all);
  // A champion outside the candidates (another lane, not on the account) is scored on its own.
  const pick = !focus ? null : all.find((r) => r.id === focus)
    ?? builds.counters({ ...query, role: null, useClient: false }).find((r) => r.id === focus) ?? null;
  const notes = builds.team(teamQuery(model, model.live ? focus : mine));
  return { opponent, all, me, mine, focus, pick, notes };
}
