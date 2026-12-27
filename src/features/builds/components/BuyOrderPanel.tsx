// The buy order: the starting items, then each item in order with why it is there, what it is
// made of and what it costs. Another opponent that changes the order plays it again.
import { useRef, type CSSProperties } from 'react';
import type { Build, ItemQuestion } from '../../../core/recommendation/generatedTypes.ts';
import { useEntrance } from '../../../shared/hooks/useEntrance.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { useGameData } from '../../database/index.ts';
import { buySteps } from '../buyOrder.ts';
import type { Found } from '../tuning.ts';
import { BuyStep } from './BuyStep.tsx';
import { GhostStep } from './GhostStep.tsx';
import { StarterStep } from './StarterStep.tsx';
import { Tuning } from './Tuning.tsx';
import { WhyButton } from './why/WhyButton.tsx';

// Six finished items: what a build has when it is there.
const USUAL_STEPS = 6;

interface Props { build: Build | null; found: Found; question?: ItemQuestion | null }

export function BuyOrderPanel({ build: known, found, question }: Props) {
  const t = useT();
  const data = useGameData();
  const build = found.items ? known : null;
  const steps = build ? buySteps(build).filter((s) => data.item(s.id)) : [];
  const list = useRef<HTMLOListElement>(null);
  useEntrance(list, steps.map((s) => s.id).join(), { from: 'translateX(-14px)', delay: 0.1 });
  return (
    <section className="sup cp-card cp-order" aria-busy={!found.failed && (!build || found.again)}>
      <div className="cp-head">
        <h2 className="cap">{t('build.order')}</h2>
        <Tuning found={found} />
        {build ? <WhyButton question={question} order={build.order} /> : null}
      </div>
      {found.failed ? null : (
        <ol ref={list} className="cp-steps" style={{ '--steps': steps.length || USUAL_STEPS } as CSSProperties}>
          {build ? (
            <>
              <StarterStep starters={build.starters} />
              {steps.map((step, i) => <BuyStep key={`${step.id}-${i}`} step={step} order={build.order} question={question} explained={found.reasons} />)}
            </>
          ) : Array.from({ length: USUAL_STEPS + 1 }, (_, i) => <GhostStep key={i} first={!i} />)}
        </ol>
      )}
    </section>
  );
}
