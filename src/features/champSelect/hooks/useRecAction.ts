// What clicking a counter-pick does. By hand it takes the player's slot. In champion select
// nothing is picked in the client: it becomes the champion in focus, or, when the player
// already has one, its details open.
import { ROLES } from '../../../core/data/types.ts';
import { useService } from '../../../shared/hooks/services.tsx';
import { ChampSelectService } from '../ChampSelectService.ts';
import type { DraftModel } from '../types.ts';

export function useRecAction(model: DraftModel, mine: string | null, openDetails: (championId: string) => void) {
  const service = useService(ChampSelectService);
  return (championId: string): 'focused' | 'details' => {
    if (!model.live) service.setAlly(ROLES.indexOf(model.myRole), championId);
    else if (!mine) service.setPreview(championId);
    else {
      openDetails(championId);
      return 'details';
    }
    return 'focused';
  };
}
