// One item of the buy order: its parts (the bought ones ticked), why, and where it stands.
import { useRef } from 'react';
import type { BuyStep } from '../../../../core/recommendation/generatedTypes.ts';
import { useBump } from '../../../../shared/hooks/useBump.ts';
import { useT, useTranslator } from '../../../../shared/i18n/useT.ts';
import { ActivePill } from '../../../../shared/ui/motion/ActivePill.tsx';
import { Ghost } from '../../../builds/index.ts';
import { ItemIcon, useGameData } from '../../../database/index.ts';
import { fmtNum } from '../../format.ts';
import { reasonTexts } from '../../reasons.ts';

export function BuyRow({ step, n, explained }: { step: BuyStep; n: number; explained: boolean }) {
  const t = useT();
  const { locale } = useTranslator();
  const data = useGameData();
  const reasons = explained ? reasonTexts(t, step) : [];
  const state = step.state === 'owned' ? t('live.bought') : step.missing > 0 ? t('live.missingN', { n: fmtNum(locale, step.missing) }) : t('live.affordShort');
  const mark = useRef<HTMLSpanElement>(null);
  useBump(mark, step.state, 1.2);
  return (
    <li className={`lv-step ${step.state}`} aria-current={step.state === 'next' ? 'step' : undefined}>
      <span className="lv-step-n num">{n}</span>
      <ItemIcon id={step.id} />
      <div className="lv-step-text" title={reasons.join('\n') || undefined}>
        <strong>{data.item(step.id)?.name}</strong>
        {explained ? <span>{reasons.join(' · ')}</span> : <Ghost shape="line wide" />}
      </div>
      <div className="lv-step-parts" aria-label={step.parts.length ? t('live.parts') : undefined}>
        {step.parts.map((p, i) => (
          <span key={`${p.id}-${i}`} className={p.owned ? 'owned' : ''} title={p.owned ? t('live.bought') : undefined}><ItemIcon id={p.id} size="sm" /></span>
        ))}
      </div>
      <span ref={mark} className="lv-step-state num">{state}</span>
      {step.state === 'next' ? <ActivePill group="buy" radius={10} /> : null}
    </li>
  );
}
