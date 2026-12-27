// The champions of the selector; those already picked or banned elsewhere cannot be chosen.
import { useTranslator } from '../../../shared/i18n/useT.ts';
import { cx, fmtWinRate } from '../../../shared/lib/format.ts';
import type { Pickable } from '../picker.ts';
import { Portrait } from './Portrait.tsx';

interface Props {
  champions: Pickable[];
  taken: Set<string>;
  // The champion in the slot, and the one Enter would choose.
  marked: (string | null)[];
  scores: Record<string, number> | null;
  measured: ReadonlySet<string>;
  onPick: (championId: string) => void;
}

export function PickerGrid({ champions, taken, marked, scores, measured, onPick }: Props) {
  const { t, locale } = useTranslator();
  return (
    <div className="draft-picker-grid">
      {champions.map((c) => (
        <button key={c.id} type="button" className={cx('draft-cell', marked.includes(c.id) && 'marked')} disabled={taken.has(c.id)}
          aria-label={taken.has(c.id) ? t('draft.used', { champion: c.name }) : undefined} onClick={() => onPick(c.id)}>
          <Portrait id={c.id} />
          <span>{c.name}</span>
          {scores?.[c.id] !== undefined ? <strong className="cap num">{fmtWinRate(measured.has(c.id) ? scores[c.id] : null, locale)}</strong> : null}
        </button>
      ))}
    </div>
  );
}
