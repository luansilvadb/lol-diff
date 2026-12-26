// The whole buy order, with what the enemy team brings that shaped it.
import { useT } from '../../../../shared/i18n/useT.ts';
import { WhyButton } from '../../../builds/index.ts';
import type { GameBuild } from '../../gameModel.ts';
import { BuyRow } from './BuyRow.tsx';

export function BuyOrderCard({ data: model }: { data: GameBuild }) {
  const t = useT();
  const { steps } = model;
  const bought = steps.filter((s) => s.state === 'owned').length;
  return (
    <section className="sup lv-card lv-order">
      <WhyButton question={model.items.question} order={model.fullIds} />
      <div className="lv-card-head">
        <h2 className="cap">{t('live.recommended')}</h2>
        <span className="num">{t('live.boughtOf', { n: bought, total: steps.length })}</span>
      </div>
      <ol>{steps.map((s, i) => <BuyRow key={`${s.id}-${i}`} step={s} n={i + 1} />)}</ol>
      {model.build.threats.length ? (
        <div className="lv-threats">
          <h3>{t('live.threatsTitle')}</h3>
          <ul>{model.build.threats.map((x) => <li key={x.key + JSON.stringify(x.params)}>{t(x.key, x.params)}</li>)}</ul>
        </div>
      ) : null}
    </section>
  );
}
