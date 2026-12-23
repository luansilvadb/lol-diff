// One item of the buy order: its parts (the bought ones ticked), why, and where it stands.
import { useT, useTranslator } from '../../../../shared/i18n/useT.ts';
import { ItemIcon, useGameData } from '../../../database/index.ts';
import { fmtNum } from '../../format.ts';
import { reasonTexts } from '../../reasons.ts';
import type { BuyStep } from '../../types.ts';

export function BuyRow({ step, n }: { step: BuyStep; n: number }) {
  const t = useT();
  const { locale } = useTranslator();
  const data = useGameData();
  const reasons = reasonTexts(t, step);
  const state = step.state === 'owned' ? t('live.bought') : step.missing > 0 ? t('live.missingN', { n: fmtNum(locale, step.missing) }) : t('live.affordShort');
  return (
    <li className={`lv-step ${step.state}`} aria-current={step.state === 'next' ? 'step' : undefined}>
      <span className="lv-step-n num">{n}</span>
      <ItemIcon id={step.id} />
      <div className="lv-step-text" title={reasons.join('\n') || undefined}>
        <strong>{data.item(step.id)?.name}</strong>
        <span>{reasons.join(' · ')}</span>
      </div>
      <div className="lv-step-parts" aria-label={step.parts.length ? t('live.parts') : undefined}>
        {step.parts.map((p, i) => (
          <span key={`${p.id}-${i}`} className={p.owned ? 'owned' : ''} title={p.owned ? t('live.bought') : undefined}><ItemIcon id={p.id} size="sm" /></span>
        ))}
      </div>
      <span className="lv-step-state num">{state}</span>
      {step.state === 'next' ? <span className="hz" aria-hidden="true" /> : null}
    </li>
  );
}
