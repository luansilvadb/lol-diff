// Opens the details window of a champion in this draft.
import { useService } from '../../../shared/hooks/services.tsx';
import { ModalController } from '../../../shared/ui/overlays/ModalController.tsx';
import { useGameData } from '../../database/index.ts';
import { DraftDetails } from '../components/DraftDetails.tsx';

export function useDetails() {
  const modal = useService(ModalController);
  const data = useGameData();
  const open = (championId: string) => {
    modal.open({ title: data.champName(championId), body: <DraftDetails championId={championId} onOpen={open} /> });
  };
  return open;
}
