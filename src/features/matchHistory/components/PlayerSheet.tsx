// Player sheet: one player of a live or past match. The champion's art with who they are on the
// left; on the right what they have in this game and how their recent games went.
import { useService } from '../../../shared/hooks/services.tsx';
import { useT } from '../../../shared/i18n/useT.ts';
import { ModalController } from '../../../shared/ui/overlays/ModalController.tsx';
import { useGameData } from '../../database/index.ts';
import { useDialogFocus } from '../hooks/useDialogFocus.ts';
import { useSheetData } from '../hooks/useSheetData.ts';
import type { SheetPlayer } from '../types.ts';
import { SheetCard } from './SheetCard.tsx';
import { SheetHistory } from './SheetHistory.tsx';
import { SheetThisGame } from './SheetThisGame.tsx';

interface Props { player: SheetPlayer; ally: boolean | null; minutes: number | null; opener: HTMLElement | null }

export function PlayerSheet({ player, ally, minutes, opener }: Props) {
  const t = useT();
  const data = useGameData();
  const modal = useService(ModalController);
  const sheet = useSheetData(player);
  const ref = useDialogFocus<HTMLDivElement>(opener);
  return (
    <div ref={ref} className="ficha" role="dialog" aria-modal="true" aria-labelledby="ficha-nome">
      <button type="button" className="ficha-close" aria-label={t('player.close')} data-autofocus onClick={() => modal.close()}>
        <svg aria-hidden="true" width="14" height="14" viewBox="0 0 14 14" fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinecap="round"><path d="M2 2l10 10M12 2L2 12" /></svg>
      </button>
      <SheetCard player={player} ally={ally} sheet={sheet} />
      <div className="ficha-body" tabIndex={0} role="group" aria-label={t('player.details', { champ: data.champName(player.championId) })}>
        <SheetThisGame player={player} minutes={minutes} />
        <SheetHistory player={player} sheet={sheet} />
      </div>
    </div>
  );
}
