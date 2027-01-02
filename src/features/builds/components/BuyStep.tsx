// One item of the buy order: its parts, its price and why it is there.
import { useTranslator } from '../../../shared/i18n/useT.ts';
import { ItemIcon, useGameData } from '../../database/index.ts';
import type { buySteps } from '../buyOrder.ts';

export function BuyStep({ step }: { step: ReturnType<typeof buySteps>[number] }) {
  const { t, locale } = useTranslator();
  const data = useGameData();
  const it = data.item(step.id);
  if (!it) return null;
  const upgrade = step.upgrade ? data.item(step.upgrade) : null;
  const reason = step.reasons[0];
  return (
    <li className="cp-step">
      <span className="cp-step-icon"><ItemIcon id={step.id} /></span>
      <strong>{it.name}</strong>
      <span className="cp-step-parts">
        {it.from.map((c, j) => <ItemIcon key={`${c}-${j}`} id={c} />)}
        <span className="num">{it.gold.total.toLocaleString(locale)}</span>
      </span>
      <span className="cp-step-why">
        {reason ? t(reason.key, reason.params) : null}
        {upgrade ? <span>{t('build.upgrade', { name: upgrade.name })}</span> : null}
      </span>
    </li>
  );
}
