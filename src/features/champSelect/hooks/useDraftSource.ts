// Which draft the screen is showing: the client's champion select or the one set by hand.
import { useService, useStore } from '../../../shared/hooks/services.tsx';
import { ClientService } from '../../client/index.ts';
import { ChampSelectService } from '../ChampSelectService.ts';
import { liveModel, manualModel, sourceOf } from '../draftModel.ts';

export function useDraftSource() {
  const client = useStore(useService(ClientService).store);
  const state = useStore(useService(ChampSelectService).store);
  const source = sourceOf(state.source, !!client.draft);
  // null: the live view without a champion select.
  const model = source === 'manual' ? manualModel(state) : client.draft ? liveModel(client.draft, state) : null;
  return { source, model };
}
