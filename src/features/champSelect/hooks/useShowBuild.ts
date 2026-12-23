// Goes to the Build screen with a champion of this draft as the target.
import { useService } from '../../../shared/hooks/services.tsx';
import { Navigator } from '../../../shared/lib/Navigator.ts';
import { ModalController } from '../../../shared/ui/overlays/ModalController.tsx';
import { BuildService } from '../../builds/index.ts';
import { championIds } from '../draftModel.ts';
import type { DraftModel } from '../types.ts';

export function useShowBuild(model: DraftModel, opponent: string | null) {
  const builds = useService(BuildService);
  const nav = useService(Navigator);
  const modal = useService(ModalController);
  return (championId: string) => {
    builds.setTarget({ championId, enemyId: opponent, role: model.myRole, enemyIds: championIds(model.enemies) });
    modal.close();
    nav.navigate('build');
  };
}
