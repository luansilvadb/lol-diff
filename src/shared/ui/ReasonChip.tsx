// A reason chip with what it brought to the score.
import type { TextKey } from '../../core/shared/json.ts';
import { useTranslator } from '../i18n/useT.ts';

interface DirectionLabels { helps: string; hurts: string }

export function ReasonChip({ reason, labels }: { reason: TextKey & { delta?: number }; labels: DirectionLabels }) {
  const { t } = useTranslator();
  const d = reason.delta ?? 0;
  const text = t(reason.key, reason.params);
  const direction = d > 0 ? { symbol: '↑', label: labels.helps } : d < 0 ? { symbol: '↓', label: labels.hurts } : null;
  return <span className={`chip ${d > 0 ? 'plus' : d < 0 ? 'minus' : ''}`}>
    {direction ? <span role="img" aria-label={direction.label}>{direction.symbol}</span> : null}{text}
  </span>;
}
