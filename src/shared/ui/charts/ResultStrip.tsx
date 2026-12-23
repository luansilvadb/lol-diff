// Results as a strip of win/loss squares (one letter each), newest first.
import { useT } from '../../i18n/useT.ts';

export function ResultStrip({ results, label }: { results: boolean[]; label?: string }) {
  const t = useT();
  return <div className="result-strip" title={label}>{results.map((w, i) => <i key={i} className={w ? 'w' : 'l'}>{t(w ? 'history.winShort' : 'history.lossShort')}</i>)}</div>;
}
