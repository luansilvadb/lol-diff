// A reason chip with what it brought to the score.
import type { TextKey } from '../../core/shared/json.ts';
import { useTranslator } from '../i18n/useT.ts';
import { fmtSigned } from '../lib/format.ts';

export function ReasonChip({ reason }: { reason: TextKey & { delta?: number } }) {
  const { t, locale } = useTranslator();
  const d = reason.delta ?? 0;
  const text = t(reason.key, reason.params);
  return <span className={`chip ${d > 0 ? 'plus' : d < 0 ? 'minus' : ''}`}>{d ? `${fmtSigned(d, locale, 1)} ${text}` : text}</span>;
}
