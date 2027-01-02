// Why the champion has its score: every reason and, when it was measured, what the score means and
// over how many matches. Nothing at all for one nothing is known of.
import type { CounterPick } from '../../../core/recommendation/generatedTypes.ts';
import { useTranslator } from '../../../shared/i18n/useT.ts';
import { ReasonChip } from '../../../shared/ui/ReasonChip.tsx';

export function PickReasons({ pick }: { pick: CounterPick }) {
  const { t } = useTranslator();
  const { measured, reasons } = pick;
  if (!measured && !reasons.length) return null;
  const labels = { helps: t('draft.helps'), hurts: t('draft.hurts') };
  return (
    <section className="draft-why">
      <h3 className="sub">{t('draft.why')}</h3>
      {reasons.length ? <div className="chips">{reasons.map((r, i) => <ReasonChip key={i} reason={r} labels={labels} />)}</div> : null}
      {measured ? <p className="muted small">{t('draft.scoreHint')} {t('draft.measured', { n: measured.matches })}</p> : null}
    </section>
  );
}
