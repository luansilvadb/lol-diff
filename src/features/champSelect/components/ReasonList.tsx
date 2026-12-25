// The headline reasons of the champion in focus, each with its weight in the score.
import type { Reason } from '../../../core/recommendation/generatedTypes.ts';
import { useT } from '../../../shared/i18n/useT.ts';

const weight = (delta = 0) => (delta > 0 ? `+${delta}` : delta < 0 ? `−${-delta}` : '');

export function ReasonList({ reasons }: { reasons: Reason[] }) {
  const t = useT();
  return (
    <ul className="draft-reasons">
      {reasons.map((r, i) => (
        <li key={i}>
          <strong className={`num ${(r.delta ?? 0) < 0 ? 'minus' : ''}`}>{weight(r.delta)}</strong>
          <span>{t(r.key, r.params)}</span>
        </li>
      ))}
    </ul>
  );
}
