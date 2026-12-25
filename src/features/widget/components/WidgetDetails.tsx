// Below the next item: the part of it already affordable, the buy order, the next skill and the
// lane opponent.
import type { PlayingGame } from '../../../core/live/types.ts';
import { useT, useTranslator } from '../../../shared/i18n/useT.ts';
import { cx } from '../../../shared/lib/format.ts';
import { ItemIcon, useGameData } from '../../database/index.ts';
import type { GameBuild } from '../../liveGame/index.ts';
import { stripView, type Purchase } from '../purchaseView.ts';
import { WidgetOpponent } from './WidgetOpponent.tsx';
import { WidgetSkill } from './WidgetSkill.tsx';

export function WidgetDetails({ game, model, purchase }: { game: PlayingGame; model: GameBuild; purchase: Purchase }) {
  const t = useT();
  const { locale } = useTranslator();
  const data = useGameData();
  const { part } = purchase;
  return (
    <>
      {part ? (
        <div className="w-row">
          <ItemIcon id={part.id} nameOnly />
          <div className="w-row-text"><span>{t('overlay.canAfford')}</span><strong>{data.item(part.id)?.name}</strong></div>
          <strong className="w-price num">{part.cost.toLocaleString(locale)}</strong>
        </div>
      ) : null}
      <div className="w-strip">
        {stripView(model, purchase).map((s, i) => (
          <div key={`${s.id}-${i}`} className={cx(s.owned && 'owned', s.next && 'next')}><ItemIcon id={s.id} nameOnly /></div>
        ))}
      </div>
      <WidgetSkill game={game} skill={model.nextSkill} />
      <WidgetOpponent opp={model.opp} />
    </>
  );
}
