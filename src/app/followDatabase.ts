// What the services of the main window worked out with the previous database, or could not for
// lack of one, is done again when another one is on screen. The components follow by themselves.
import type { ClientService } from '../features/client/index.ts';
import type { DatabaseService } from '../features/database/index.ts';
import type { MatchHistoryService } from '../features/matchHistory/index.ts';
import type { ModalController } from '../shared/ui/overlays/ModalController.tsx';
import type { TooltipController } from '../shared/ui/overlays/TooltipController.ts';

export interface Followers {
  database: DatabaseService;
  client: ClientService;
  history: MatchHistoryService;
  tooltip: TooltipController;
  modal: ModalController;
}

export function followDatabase({ database, client, history, tooltip, modal }: Followers) {
  let seen = database.data;
  database.store.subscribe(() => {
    const { data } = database;
    if (data === seen) return;
    seen = data;
    tooltip.hide();
    modal.closeCaptured();
    if (!data) return;
    client.databaseChanged();
    void history.refresh();
  });
}
