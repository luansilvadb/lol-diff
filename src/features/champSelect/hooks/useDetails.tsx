// The details window of a champion in this draft. It belongs to the screen that opens it: leaving
// that screen closes it. One still being prepared is dropped by leaving, and by another choice of
// the player's (a champion, an opponent): it was asked for over the draft as it was.
import { useEffect } from 'react';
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
  useEffect(() => {
    const unsubscribe = champSelect.store.subscribe(() => modal.abandon());
    return () => { unsubscribe(); modal.close(); };
  }, [champSelect, modal]);
  const open = (championId: string) => {
    const spec = () => ({ title: data.champName(championId), body: <DraftDetails championId={championId} onOpen={open} /> });
    const state = champSelect.store.get();
    const { source, model } = currentDraft(client.store.get().draft, state);
    if (!model) { modal.open(spec()); return; }
    // Worked out before the window opens, so that it does not open empty and then grow.
    const asked = { source, model, marked: state.opponent, preview: state.preview, championId };
    void modal.openWhen(prepare(engine, draftQuestion(engine, data, asked)), spec);
  };
  return open;
}
