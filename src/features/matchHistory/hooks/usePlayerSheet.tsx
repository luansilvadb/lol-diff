// Opens the player sheet in the modal. The sheet draws its own head and close button
// (styles/player-sheet.css hides the modal's).
import { useContext } from 'react';
import { useService } from '../../../shared/hooks/services.tsx';
import { useT } from '../../../shared/i18n/useT.ts';
import { ModalController } from '../../../shared/ui/overlays/ModalController.tsx';
import { PlayerSheet } from '../components/PlayerSheet.tsx';
import { MatchMinutes } from '../matchClock.ts';
import type { SheetPlayer } from '../types.ts';

export function usePlayerSheet() {
  const modal = useService(ModalController);
  const minutes = useContext(MatchMinutes);
  const t = useT();
  return (player: SheetPlayer, { ally = null }: { ally?: boolean | null } = {}) => {
    const opener = document.activeElement instanceof HTMLElement ? document.activeElement : null;
    modal.open({ title: t('player.title'), body: <PlayerSheet player={player} ally={ally} minutes={minutes} opener={opener} /> });
  };
}
