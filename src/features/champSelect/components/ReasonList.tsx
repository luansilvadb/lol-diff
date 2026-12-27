// The headline reasons of the champion in focus, each with its weight in the score.
import type { Reason } from '../../../core/recommendation/generatedTypes.ts';
import { useTranslator } from '../../../shared/i18n/useT.ts';
import { fmtSigned } from '../../../shared/lib/format.ts';

export function ReasonList({ reasons }: { reasons: Reason[] }) {
  const { t, locale } = useTranslator();
  return (
    <ul className="draft-reasons">
      {reasons.map((r, i) => (
        <li key={i}>
          {r.delta ? <strong className={`num ${r.delta < 0 ? 'minus' : ''}`}>{fmtSigned(r.delta, locale, 1)}</strong> : null}
          <span>{t(r.key, r.params)}</span>
        </li>
      ))}
    </ul>
  );
}
