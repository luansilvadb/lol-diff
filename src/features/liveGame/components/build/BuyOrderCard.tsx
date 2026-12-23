// The whole buy order, with what the enemy team brings that shaped it.
import type { PlayingGame } from '../../../../core/live/types.ts';
import { useT } from '../../../../shared/i18n/useT.ts';
import { useGameData } from '../../../database/index.ts';
import { boughtCount, buySteps } from '../../buyList.ts';
import type { GameBuild } from '../../gameModel.ts';
import { BuyRow } from './BuyRow.tsx';

export function BuyOrderCard({ game, data: model }: { game: PlayingGame; data: GameBuild }) {
  const t = useT();
  const data = useGameData();
  const steps = buySteps(data.db, game, model);
  return (
    <section className="sup lv-card lv-order">
      <div className="lv-card-head">
        <h2 className="cap">{t('live.recommended')}</h2>
        <span className="num">{t('live.boughtOf', { n: boughtCount(steps), total: steps.length })}</span>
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
