// Everything the widget shows during a match, drawn by the widget window and by the sample in
// Settings. The last line has the gold held, the time to come back while dead and the move button.
import type { ReactNode } from 'react';
import type { LivePlayer, PlayingGame } from '../../../core/live/types.ts';
import { useT, useTranslator } from '../../../shared/i18n/useT.ts';
import type { Found } from '../../builds/index.ts';
import type { GameBuild } from '../../liveGame/index.ts';
import { MoveButton } from './MoveButton.tsx';
import { WidgetBuild } from './WidgetBuild.tsx';
import { WidgetOpponent } from './WidgetOpponent.tsx';
import { WidgetWait } from './WidgetWait.tsx';

interface Props { game: PlayingGame; opp: LivePlayer | null; model: GameBuild | null; found: Found; move?: ReactNode }

export function WidgetBody({ game, opp, model, found, move = <MoveButton /> }: Props) {
  const t = useT();
  const { locale } = useTranslator();
  return (
    <>
      {model ? <WidgetBuild game={game} model={model} found={found} /> : <WidgetWait found={found} />}
      <WidgetOpponent opp={opp} />
      <div className="w-foot">
        <span className="w-gold num">{t('overlay.yourGold', { n: game.me.gold.toLocaleString(locale) })}</span>
        {game.me.dead ? <span className="num">{t('live.deadBack')} {t('live.seconds', { n: game.me.respawn })}</span> : null}
        <span className="spacer" />
        {move}
      </div>
    </>
  );
}
