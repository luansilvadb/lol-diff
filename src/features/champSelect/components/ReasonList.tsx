// The headline reasons of the champion in focus, with a direction when they affect the score.
import type { Reason } from '../../../core/recommendation/generatedTypes.ts';
import { useTranslator } from '../../../shared/i18n/useT.ts';
import { reasonDirection } from '../focus.ts';

export function ReasonList({ reasons }: { reasons: Reason[] }) {
  const { t } = useTranslator();
  return (
    <ul className="draft-reasons">
      {reasons.map((r, i) => {
        const direction = reasonDirection(r.delta);
        return <li key={i}>
          {direction ? <span role="img" aria-label={t(direction.key)}>{direction.symbol}</span> : null}
          <span>{t(r.key, r.params)}</span>
        </li>;
      })}
    </ul>
  );
}
