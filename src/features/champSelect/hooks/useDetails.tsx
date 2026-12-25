// Opens the details window of a champion in this draft.
import { useService } from '../../../shared/hooks/services.tsx';
import { ModalController } from '../../../shared/ui/overlays/ModalController.tsx';
import { EngineService, prepare } from '../../builds/index.ts';
import { ClientService } from '../../client/index.ts';
import { useGameData } from '../../database/index.ts';
import { ChampSelectService } from '../ChampSelectService.ts';
import { DraftDetails } from '../components/DraftDetails.tsx';
import { currentDraft } from '../draftModel.ts';
import { draftQuestion } from '../draftScreen.ts';

export function useDetails() {
  const modal = useService(ModalController);
  const data = useGameData();
  const engine = useService(EngineService);
  const client = useService(ClientService);
  const champSelect = useService(ChampSelectService);
  const open = (championId: string) => {
    const show = () => { modal.open({ title: data.champName(championId), body: <DraftDetails championId={championId} onOpen={open} /> }); };
    const state = champSelect.store.get();
    const { source, model } = currentDraft(client.store.get().draft, state);
    if (!model) return show();
    // Worked out before the window opens, so that it does not open empty and then grow.
    const asked = { source, model, marked: state.opponent, preview: state.preview, championId };
    void prepare(engine, draftQuestion(engine, data, asked)).then(show);
  };
  return open;
}
