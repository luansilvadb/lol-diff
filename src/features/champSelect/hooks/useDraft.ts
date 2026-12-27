// The draft screen's answer from the engine for the draft as it stands, or for one champion of it
// (details window). The one on screen stays while the next is worked out.
import { useService, useStore } from '../../../shared/hooks/services.tsx';
import { EngineService, useEngine } from '../../builds/index.ts';
import { ClientService } from '../../client/index.ts';
import { useGameData } from '../../database/index.ts';
import { MatchHistoryService } from '../../matchHistory/index.ts';
import { SettingsService } from '../../settings/index.ts';
import { ChampSelectService } from '../ChampSelectService.ts';
import { draftQuestion, drawnOver } from '../draftScreen.ts';
import type { DraftModel, Source } from '../types.ts';

export function useDraft(source: Source, model: DraftModel | null, championId?: string) {
  const data = useGameData();
  const engine = useService(EngineService);
  const state = useStore(useService(ChampSelectService).store);
  // The history, the pool and the client's champions change the recommendations too.
  useStore(useService(MatchHistoryService).store);
  useStore(useService(SettingsService).store);
  useStore(useService(ClientService).store);
  const asked = model ? { source, model, marked: state.opponent, preview: state.preview, championId } : null;
  const shown = useEngine(asked ? draftQuestion(engine, data, asked) : null);
  return { ...shown, value: shown.value && model ? drawnOver(model, shown.value, shown.old) : shown.value };
}
