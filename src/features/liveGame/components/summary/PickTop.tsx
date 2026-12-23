// The head of the suggestion card: what to buy, the gold still missing and the line that fills
// as the gold comes in and lights up when it is all there.
import type { ReactNode } from 'react';
import * as m from 'motion/react-m';
import { useT, useTranslator } from '../../../../shared/i18n/useT.ts';
import { Counter } from '../../../../shared/ui/motion/Counter.tsx';
import { FILL, POP } from '../../../../shared/ui/motion/transitions.ts';
import { fmtNum } from '../../format.ts';

interface Props {
  art: ReactNode;
  kicker: string;
  title: string;
  // null when there is nothing left to save for.
  cost: number | null;
  gold: number;
}

export function PickTop({ art, kicker, title, cost, gold }: Props) {
  const t = useT();
  const { locale } = useTranslator();
  const missing = cost === null ? 0 : Math.max(0, cost - gold);
  return (
    <div className="lv-pick-top">
      <div className="lv-pick-head">
        {art}
        <div className="lv-pick-name">
          <div className="lv-kicker">{kicker}</div>
          <h2 className="cap">{title}</h2>
        </div>
        {cost === null ? null : missing > 0 ? (
          <div className="lv-pick-missing">
            <div>{t('live.missingLabel')}</div>
            <div className="lv-big cap num"><Counter value={missing} format={(v) => fmtNum(locale, v)} /></div>
          </div>
        ) : <m.div className="lv-pick-missing ready cap" initial={{ scale: 0.7, opacity: 0 }} animate={{ scale: 1, opacity: 1 }} transition={POP}>{t('live.affordNow')}</m.div>}
      </div>
      {cost === null ? null : (
        <div>
          <div className={`lv-progress ${missing > 0 ? '' : 'full'}`} aria-hidden="true">
            <m.i initial={{ scaleX: 0 }} animate={{ scaleX: Math.min(1, gold / Math.max(1, cost)) }} transition={FILL} style={{ originX: 0 }} />
          </div>
          <div className="lv-gold-of num">{t('live.goldOf', { have: fmtNum(locale, Math.min(gold, cost)), cost: fmtNum(locale, cost) })}</div>
        </div>
      )}
    </div>
  );
}
