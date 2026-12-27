// The player a window opened from the loading screen is about, as the client tells of them now.
// Closes the window when they are gone.
import { useEffect, useRef } from 'react';
import { useService, useStore } from '../../../shared/hooks/services.tsx';
import { ModalController } from '../../../shared/ui/overlays/ModalController.tsx';
import { AccountService } from '../../account/index.ts';
import { ClientService } from '../../client/index.ts';
import { useMaybeGameData } from '../../database/index.ts';
import { detailOf, type Detail, type PlayerSubject } from '../loadingDetail.ts';
import { loadingSides } from '../loadingModel.ts';

export function useLoadingDetail(subject: PlayerSubject): Detail | null {
  const modal = useService(ModalController);
  const data = useMaybeGameData();
  const { roster } = useStore(useService(ClientService).store);
  const { profile } = useStore(useService(AccountService).store);
  const detail = data && roster?.length ? detailOf(loadingSides(roster, profile?.puuid), subject) : null;
  useEffect(() => { if (!detail) modal.close(); }, [detail, modal]);
  // A window on its way out keeps what it was showing.
  const last = useRef<Detail | null>(null);
  if (detail) last.current = detail;
  return data ? last.current : null;
}
