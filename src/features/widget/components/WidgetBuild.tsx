// What the widget says of the build: the next item, the part of it already affordable, the buy order
// and the next skill.
import type { PlayingGame } from '../../../core/live/types.ts';
import type { MatchAnswer } from '../../../core/recommendation/generatedTypes.ts';
import { useT, useTranslator } from '../../../shared/i18n/useT.ts';
import { cx } from '../../../shared/lib/format.ts';
import { ItemIcon, useGameData } from '../../database/index.ts';
import { purchaseView, stripView } from '../purchaseView.ts';
import { WidgetNext } from './WidgetNext.tsx';
import { WidgetSkill } from './WidgetSkill.tsx';

export function WidgetBuild({ game, model }: { game: PlayingGame; model: MatchAnswer }) {
  const t = useT();
  const { locale } = useTranslator();
  const data = useGameData();
  const purchase = purchaseView(data, game, model);
  const { part } = purchase;
  return (
    <>
      <WidgetNext model={model} purchase={purchase} />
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
    </>
  );
}
