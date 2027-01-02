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
  onPick: (championId: string) => void;
}

export function PickerGrid({ champions, taken, marked, scores, onPick }: Props) {
  const { t, locale } = useTranslator();
  return (
    <div className="draft-picker-grid">
      {champions.map((c) => (
        <button key={c.id} type="button" className={cx('draft-cell', marked.includes(c.id) && 'marked')} disabled={taken.has(c.id)}
          aria-label={taken.has(c.id) ? t('draft.used', { champion: c.name }) : undefined} onClick={() => onPick(c.id)}>
          <Portrait id={c.id} />
          <span>{c.name}</span>
          {scores?.[c.id] === undefined ? null : <strong className="cap num">{fmtWinRate(scores[c.id], locale)}</strong>}
        </button>
      ))}
    </div>
  );
}
