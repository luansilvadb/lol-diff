// The whole buy order, or its place while it is being worked out.
import { useT } from '../../../../shared/i18n/useT.ts';
import { Ghost, Tuning, WhyButton, type Found } from '../../../builds/index.ts';
import type { GameBuild } from '../../gameModel.ts';
import { BuyRow } from './BuyRow.tsx';

// Six finished items: what a build has when it is there.
const ROWS = 6;

function GhostRow({ n }: { n: number }) {
  return (
    <li className="lv-step" aria-hidden="true">
      <span className="lv-step-n num">{n}</span>
      <Ghost shape="item-icon" />
      <div className="lv-step-text"><Ghost shape="line" /><Ghost shape="line wide" /></div>
    </li>
  );
}

export function BuyOrderCard({ data: model, found }: { data: GameBuild | null; found: Found }) {
  const t = useT();
  const steps = model?.steps ?? [];
  const bought = steps.filter((s) => s.state === 'owned').length;
  return (
    <section className="sup lv-card lv-order" aria-busy={!found.failed && !model}>
      {model ? <WhyButton question={model.items.question} order={model.fullIds} /> : null}
      <div className="lv-card-head">
        <h2 className="cap">{t('live.recommended')} <Tuning found={found} quiet={!!model} /></h2>
        {model ? <span className="num">{t('live.boughtOf', { n: bought, total: steps.length })}</span> : null}
      </div>
      {found.failed ? null : (
        <ol>
          {model ? steps.map((s, i) => <BuyRow key={`${s.id}-${i}`} step={s} n={i + 1} explained={found.reasons} />)
            : Array.from({ length: ROWS }, (_, i) => <GhostRow key={i} n={i + 1} />)}
        </ol>
      )}
    </section>
  );
}
