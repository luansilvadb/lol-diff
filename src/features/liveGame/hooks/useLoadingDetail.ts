// The content of a window opened from the loading screen, read from what the screen reads: a base
// that arrives redraws it. Closes the window when its subject is gone.
import { useEffect, useRef } from 'react';
import { useService, useStore } from '../../../shared/hooks/services.tsx';
import { ModalController } from '../../../shared/ui/overlays/ModalController.tsx';
import { AccountService } from '../../account/index.ts';
import { EngineService } from '../../builds/index.ts';
import { ClientService } from '../../client/index.ts';
import { useMaybeGameData } from '../../database/index.ts';
import { detailOf, type Detail, type DetailSubject } from '../loadingDetail.ts';
import { loadingOnScreen, useLoadingMatch } from './useLoadingMatch.ts';

export function useLoadingDetail(subject: DetailSubject): Detail | null {
  const modal = useService(ModalController);
  const engine = useService(EngineService);
  const data = useMaybeGameData();
  const { roster } = useStore(useService(ClientService).store);
  const { profile } = useStore(useService(AccountService).store);
  const there = !!data && !!roster?.length;
  const match = useLoadingMatch(there ? roster : null, profile?.puuid ?? null);
  const detail = match ? detailOf(match, subject) : null;
  // No answer yet is not a subject that is gone; an answer without it is.
  const gone = !there || (!!match && !detail);
  useEffect(() => { if (gone) modal.close(); }, [gone, modal]);
  // Until its own answer arrives the window shows what the screen behind it does: its question is
  // another one if something the answer depends on changed since that was drawn, as when the
  // history syncs. A window on its way out keeps what it was showing.
  const last = useRef<Detail | null>(null);
  const shown = last.current ? undefined : loadingOnScreen(engine);
  if (shown) last.current = detailOf(shown, subject);
  if (detail) last.current = detail;
  return data ? detail ?? last.current : null;
}
