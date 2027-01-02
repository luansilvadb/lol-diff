// Everything the widget shows during a match, drawn by the widget window and by the sample in
// Settings. The last line has the gold held, the time to come back while dead and the move button.
import type { ReactNode } from 'react';
import type { LivePlayer, PlayingGame } from '../../../core/live/types.ts';
import type { MatchAnswer } from '../../../core/recommendation/generatedTypes.ts';
import { useT, useTranslator } from '../../../shared/i18n/useT.ts';
import { MoveButton } from './MoveButton.tsx';
import { WidgetBuild } from './WidgetBuild.tsx';
import { WidgetOpponent } from './WidgetOpponent.tsx';

interface Props { game: PlayingGame; opp: LivePlayer | null; model: MatchAnswer | null; move?: ReactNode }

export function WidgetBody({ game, opp, model, move = <MoveButton /> }: Props) {
  const t = useT();
  const { locale } = useTranslator();
  return (
    <>
      {model ? <WidgetBuild game={game} model={model} /> : <p className="w-note">{t('build.failed')}</p>}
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
