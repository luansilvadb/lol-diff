// Why the champion has its score: every reason, what the score means and, when it was measured,
// over how many matches.
import type { CounterPick } from '../../../core/recommendation/generatedTypes.ts';
import { useTranslator } from '../../../shared/i18n/useT.ts';
import { ReasonChip } from '../../../shared/ui/ReasonChip.tsx';

export function PickReasons({ pick }: { pick: CounterPick }) {
  const { t } = useTranslator();
  const { measured, reasons } = pick;
  const sure = measured && t('draft.measured', { n: measured.matches });
  const labels = { helps: t('draft.helps'), hurts: t('draft.hurts') };
  return (
    <section className="draft-why">
      <h3 className="sub">{t('draft.why')}</h3>
      {reasons.length ? <div className="chips">{reasons.map((r, i) => <ReasonChip key={i} reason={r} labels={labels} />)}</div> : null}
      <p className="muted small">{t('draft.scoreHint')} {sure}</p>
    </section>
  );
}
