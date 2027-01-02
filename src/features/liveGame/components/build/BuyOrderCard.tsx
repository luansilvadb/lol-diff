// The whole buy order.
import type { MatchAnswer } from '../../../../core/recommendation/generatedTypes.ts';
import { useT } from '../../../../shared/i18n/useT.ts';
import { BuyRow } from './BuyRow.tsx';

export function BuyOrderCard({ data: { steps } }: { data: MatchAnswer }) {
  const t = useT();
  const bought = steps.filter((s) => s.state === 'owned').length;
  return (
    <section className="sup lv-card lv-order">
      <div className="lv-card-head">
        <h2 className="cap">{t('live.recommended')}</h2>
        <span className="num">{t('live.boughtOf', { n: bought, total: steps.length })}</span>
      </div>
      <ol>{steps.map((s, i) => <BuyRow key={`${s.id}-${i}`} step={s} n={i + 1} />)}</ol>
    </section>
  );
}
