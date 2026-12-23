// Shows a champion's art behind the window while the calling screen is mounted; without a
// champion there is none.
import { useEffect } from 'react';
import { useService } from '../../hooks/services.tsx';
import { BackdropController, type BackdropIntensity } from './BackdropController.ts';

export function useBackdrop(championId: string | null | undefined, intensity: BackdropIntensity) {
  const backdrop = useService(BackdropController);
  useEffect(() => (championId ? backdrop.show({ championId, intensity }) : undefined), [backdrop, championId, intensity]);
}
