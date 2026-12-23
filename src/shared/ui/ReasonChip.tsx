// A reason chip with its score delta.
import type { TextKey } from '../../core/shared/json.ts';
import { useT } from '../i18n/useT.ts';

export function ReasonChip({ reason }: { reason: TextKey & { delta?: number } }) {
  const t = useT();
  const d = reason.delta;
  const cls = d !== undefined && d > 0 ? 'plus' : d !== undefined && d < 0 ? 'minus' : '';
  return <span className={`chip ${cls}`}>{`${d !== undefined && d > 0 ? '+' : ''}${d ?? ''} ${t(reason.key, reason.params)}`.trim()}</span>;
}
