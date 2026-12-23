// The widget's main block: what to buy next (or the starting items), the gold still missing, the
// line that fills as it comes in and the main reason for the item.
import { useT, useTranslator } from '../../../shared/i18n/useT.ts';
import { cx } from '../../../shared/lib/format.ts';
import { ItemIcon, useGameData } from '../../database/index.ts';
import type { GameBuild } from '../../liveGame/index.ts';
import { goldFraction, type Purchase } from '../purchaseView.ts';

export function WidgetNext({ model, purchase }: { model: GameBuild; purchase: Purchase }) {
  const t = useT();
  const { locale } = useTranslator();
  const data = useGameData();
  const { state, items, cost, missing } = purchase;
  const done = state === 'done';
  const ready = !done && missing === 0;
  const why = state === 'item' ? model.build.next?.reasons?.[0] : null;
  const title = state === 'item' ? data.item(items[0].id)?.name : t(done ? 'live.doneTitle' : 'live.starters');
  const num = (n: number) => n.toLocaleString(locale);
  return (
    <div className="w-next">
      <div className="w-next-top">
        {done ? null : (
          <div className={cx('w-art', items.length > 1 && 'many')}>{items.map((s) => <ItemIcon key={s.id} id={s.id} count={s.count} nameOnly />)}</div>
        )}
        <div className={cx('w-title', ready && 'ready')}>
          <span>{t(ready ? 'overlay.canAfford' : state === 'item' ? 'live.nextItem' : 'live.suggestion')}</span>
          <strong>{title}</strong>
        </div>
        {done ? null : (
          <div className="w-cost num">
            <span>{t(ready ? 'overlay.price' : 'live.missingWord')}</span>
            <strong className="cap">{num(ready ? cost : missing)}</strong>
            {ready ? null : <span>{t('overlay.ofPrice', { n: num(cost) })}</span>}
          </div>
        )}
      </div>
      {done ? <p className="w-note">{t('overlay.doneHint')}</p> : (
        <div className={cx('w-progress', ready && 'full')} aria-hidden="true"><i style={{ transform: `scaleX(${goldFraction(purchase)})` }} /></div>
      )}
      {why ? <p className="w-note">{t(why.key, why.params)}</p> : null}
    </div>
  );
}
