// The buy order: the starting items, then each item in order with why it is there, what it is
// made of and what it costs. Another opponent that changes the order plays it again.
import { useRef, type CSSProperties } from 'react';
import type { Build, ItemQuestion } from '../../../core/recommendation/generatedTypes.ts';
import { useEntrance } from '../../../shared/hooks/useEntrance.ts';
import { useTranslator } from '../../../shared/i18n/useT.ts';
import { ItemIcon, useGameData } from '../../database/index.ts';
import { buySteps } from '../buyOrder.ts';
import { StarterStep } from './StarterStep.tsx';
import { WhyButton } from './why/WhyButton.tsx';

export function BuyOrderPanel({ build, question }: { build: Build; question?: ItemQuestion | null }) {
  const { t, locale } = useTranslator();
  const data = useGameData();
  const steps = buySteps(build).filter((s) => data.item(s.id));
  const list = useRef<HTMLOListElement>(null);
  useEntrance(list, steps.map((s) => s.id).join(), { from: 'translateX(-14px)', delay: 0.1 });
  return (
    <section className="sup cp-card cp-order">
      <div className="cp-head">
        <h2 className="cap">{t('build.order')}</h2>
        <span>{t('build.class', { cls: t(`class.${build.cls}`) })}</span>
        {build.threats.length ? (
          <ul className="cp-threats" aria-label={t('build.threats')}>{build.threats.map((x, i) => <li key={i}>{t(x.key, x.params)}</li>)}</ul>
        ) : null}
        <WhyButton question={question} order={build.order} />
      </div>
      <ol ref={list} className="cp-steps" style={{ '--steps': steps.length } as CSSProperties}>
        <StarterStep starters={build.starters} />
        {steps.map((step, i) => {
          const it = data.item(step.id)!;
          const upgrade = step.upgrade ? data.item(step.upgrade) : null;
          const reason = step.reasons[0];
          return (
            <li key={`${step.id}-${i}`} className="cp-step">
              <WhyButton question={question} order={build.order} item={step.id} />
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
        })}
      </ol>
      <p className="cp-hint">{t('build.orderHint')}</p>
    </section>
  );
}
