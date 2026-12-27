// The widget's main block: what to buy next (or the starting items), the gold still missing, the
// line that fills as it comes in and the main reason for the item. Only another item moves
// anything: this is drawn over the game, which needs the computer more.
import { useRef } from 'react';
import { useEntrance } from '../../../shared/hooks/useEntrance.ts';
import { useT, useTranslator } from '../../../shared/i18n/useT.ts';
import { cx } from '../../../shared/lib/format.ts';
import { Ghost, Tuning, type Found } from '../../builds/index.ts';
import { ItemIcon, useGameData } from '../../database/index.ts';
import type { GameBuild } from '../../liveGame/index.ts';
import { goldFraction, type Purchase } from '../purchaseView.ts';

// What the line above the name says.
function kickerKey(state: Purchase['state'], ready: boolean) {
  if (ready) return 'overlay.canAfford';
  return state === 'item' ? 'live.nextItem' : 'live.suggestion';
}

// The gold still missing and the price, or only the price once it can be paid.
function Price({ ready, cost, missing }: { ready: boolean; cost: number; missing: number }) {
  const t = useT();
  const { locale } = useTranslator();
  const num = (n: number) => n.toLocaleString(locale);
  return (
    <div className="w-cost num">
      <span>{t(ready ? 'overlay.price' : 'live.missingWord')}</span>
      <strong className="cap">{num(ready ? cost : missing)}</strong>
      {ready ? null : <span>{t('overlay.ofPrice', { n: num(cost) })}</span>}
    </div>
  );
}

export function WidgetNext({ model, purchase, found }: { model: GameBuild; purchase: Purchase; found: Found }) {
  const t = useT();
  const data = useGameData();
  const { state, items, cost, missing } = purchase;
  const done = state === 'done';
  const ready = !done && missing === 0;
  const why = state === 'item' && found.reasons ? model.build.next?.reasons?.[0] : null;
  const title = state === 'item' ? data.item(items[0].id)?.name : t(done ? 'live.doneTitle' : 'live.starters');
  const top = useRef<HTMLDivElement>(null);
  useEntrance(top, items.map((s) => s.id).join(), { first: false, from: 'translateX(-12px)' });
  return (
    <div className="w-next">
      <div ref={top} className="w-next-top">
        {done ? null : (
          <div className={cx('w-art', items.length > 1 && 'many')}>{items.map((s) => <ItemIcon key={s.id} id={s.id} count={s.count} nameOnly />)}</div>
        )}
        <div className={cx('w-title', ready && 'ready')}>
          <span>{t(kickerKey(state, ready))} <Tuning found={found} quiet /></span>
          <strong>{title}</strong>
        </div>
        {done ? null : <Price ready={ready} cost={cost} missing={missing} />}
      </div>
      {done ? <p className="w-note">{t('overlay.doneHint')}</p> : (
        <div className="w-progress" aria-hidden="true"><i style={{ transform: `scaleX(${goldFraction(purchase)})` }} /></div>
      )}
      {why ? <p className="w-note">{t(why.key, why.params)}</p> : state === 'item' && !found.reasons ? <Ghost shape="line wide" /> : null}
    </div>
  );
}
