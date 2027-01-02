// The buy order: the starting items, then each item in order with why it is there, what it is
// made of and what it costs. Another opponent that changes the order plays it again.
import { useRef, type CSSProperties } from 'react';
import type { Build } from '../../../core/recommendation/generatedTypes.ts';
import { useEntrance } from '../../../shared/hooks/useEntrance.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { useGameData } from '../../database/index.ts';
import { buySteps } from '../buyOrder.ts';
import { BuyStep } from './BuyStep.tsx';
import { StarterStep } from './StarterStep.tsx';

export function BuyOrderPanel({ build }: { build: Build }) {
  const t = useT();
  const data = useGameData();
  const steps = buySteps(build).filter((s) => data.item(s.id));
  const list = useRef<HTMLOListElement>(null);
  useEntrance(list, steps.map((s) => s.id).join(), { from: 'translateX(-14px)', delay: 0.1 });
  return (
    <section className="sup cp-card cp-order">
      <h2 className="cap">{t('build.order')}</h2>
      <ol ref={list} className="cp-steps" style={{ '--steps': steps.length } as CSSProperties}>
        <StarterStep starters={build.starters} />
        {steps.map((step, i) => <BuyStep key={`${step.id}-${i}`} step={step} />)}
      </ol>
    </section>
  );
}
