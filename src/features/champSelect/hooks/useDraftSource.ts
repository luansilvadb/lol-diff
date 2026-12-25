// Which draft the screen is showing: the client's champion select or the one set by hand.
import { useService, useStore } from '../../../shared/hooks/services.tsx';
import { ClientService } from '../../client/index.ts';
import { ChampSelectService } from '../ChampSelectService.ts';
import { currentDraft } from '../draftModel.ts';

export function useDraftSource() {
  const client = useStore(useService(ClientService).store);
  const state = useStore(useService(ChampSelectService).store);
  return currentDraft(client.draft, state);
}
