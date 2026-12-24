// Where a player sheet's account and games come from: the account's own from what History holds
// (with or without the client), anyone else's from the client.
import { isDemoPuuid } from '../../../core/demo/players.ts';
import { useService, useStore } from '../../../shared/hooks/services.tsx';
import { useAsync } from '../../../shared/hooks/useAsync.ts';
import { AccountService } from '../../account/index.ts';
import { ClientService } from '../../client/index.ts';
import { useMaybeGameData } from '../../database/index.ts';
import { MatchHistoryService } from '../MatchHistoryService.ts';
import { sheetData, type SheetData } from '../sheetData.ts';
import type { SheetPlayer } from '../types.ts';

export type { SheetAccount, SheetData, SheetMissing } from '../sheetData.ts';

export function useSheetData(player: SheetPlayer): SheetData {
  const history = useService(MatchHistoryService);
  const { matches } = useStore(history.store);
  const { profile } = useStore(useService(AccountService).store);
  const connected = useStore(useService(ClientService).store).lcu.connected;
  const version = useMaybeGameData()?.version;
  const { puuid } = player;
  const self = !!puuid && puuid === profile?.puuid;
  const simulated = !!puuid && isDemoPuuid(puuid);
  const reachable = !!puuid && !self && (connected || simulated);
  const remote = useAsync(() => (reachable && puuid ? history.player(puuid) : Promise.resolve(null)), [puuid, reachable, version]);
  return sheetData({ puuid, self, simulated, reachable, profile, matches, remote });
}
