// What the client and the game are doing right now, as the navigation rules read it
// (core/navigation).
import type { MatchSignals } from '../core/navigation/stages.ts';
import { useService, useStore } from '../shared/hooks/services.tsx';
import { ClientService } from '../features/client/index.ts';
import { isPlaying, LiveGameService } from '../features/liveGame/index.ts';

export function useMatchSignals(): MatchSignals {
  const { phase, mode, draft } = useStore(useService(ClientService).store);
  const { game, demo } = useStore(useService(LiveGameService).store);
  return { phase, supported: !mode || mode.supported, draft: !!draft, playing: isPlaying(game), demo };
}
