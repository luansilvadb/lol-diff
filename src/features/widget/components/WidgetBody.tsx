// Everything the widget shows during a match, drawn by the widget window and by the sample in
// Settings. The last line has the gold held, the time to come back while dead and the move button.
import type { ReactNode } from 'react';
import type { PlayingGame } from '../../../core/live/types.ts';
import { useT, useTranslator } from '../../../shared/i18n/useT.ts';
import { useGameData } from '../../database/index.ts';
import type { GameBuild } from '../../liveGame/index.ts';
import { purchaseView } from '../purchaseView.ts';
import { MoveButton } from './MoveButton.tsx';
import { WidgetDetails } from './WidgetDetails.tsx';
import { WidgetNext } from './WidgetNext.tsx';

export function WidgetBody({ game, model, move = <MoveButton /> }: { game: PlayingGame; model: GameBuild; move?: ReactNode }) {
  const t = useT();
  const { locale } = useTranslator();
  const purchase = purchaseView(useGameData(), game, model);
  return (
    <>
      <WidgetNext model={model} purchase={purchase} />
      <WidgetDetails game={game} model={model} purchase={purchase} />
      <div className="w-foot">
        <span className="w-gold num">{t('overlay.yourGold', { n: game.me.gold.toLocaleString(locale) })}</span>
        {game.me.dead ? <span className="num">{t('live.deadBack')} {t('live.seconds', { n: game.me.respawn })}</span> : null}
        <span className="spacer" />
        {move}
      </div>
    </>
  );
}
