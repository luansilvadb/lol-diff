// Why the champion has its score: every reason, what the score means and how sure of it one can be.
import type { CounterPick } from '../../../core/recommendation/generatedTypes.ts';
import { useTranslator } from '../../../shared/i18n/useT.ts';
import { fmtFixed } from '../../../shared/lib/format.ts';
import { ReasonChip } from '../../../shared/ui/ReasonChip.tsx';

export function PickReasons({ pick }: { pick: CounterPick }) {
  const { t, locale } = useTranslator();
  const { measured, reasons } = pick;
  const sure = measured && t('draft.measured', { n: measured.matches, margin: fmtFixed(measured.margin, locale, 1) });
  return (
    <section className="draft-why">
      <h3 className="sub">{t('draft.why')}</h3>
      {reasons.length ? <div className="chips">{reasons.map((r, i) => <ReasonChip key={i} reason={r} />)}</div> : null}
      <p className="muted small">{t('draft.scoreHint')} {sure}</p>
    </section>
  );
}
