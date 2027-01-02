// The six best picks under the draft, for the lane, with and against whoever is already in it. While
// nobody is they are only the most played, and are called that.
import type { Role } from '../../../core/data/types.ts';
import type { CounterPick } from '../../../core/recommendation/generatedTypes.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { RecCard } from './RecCard.tsx';

export const SHOWN_RECS = 6;

interface Props { recs: CounterPick[]; focus: string | null; role: Role; onPick: (championId: string) => void }

export function RecStrip({ recs, focus, role, onPick }: Props) {
  const t = useT();
  const lane = t(`role.${role}`);
  const shown = recs.slice(0, SHOWN_RECS);
  const crossed = shown.some((r) => r.measured);
  const title = t(crossed ? 'draft.recommendations' : 'draft.mostPlayed');
  return (
    <section className="draft-recs" aria-label={title}>
      <div className="draft-recs-head">
        <h2 className="cap">{title}</h2>
        <span>{t(crossed ? 'draft.recsCrossed' : 'draft.recsBlind', { role: lane })}</span>
      </div>
      {recs.length ? (
        <div className="draft-rec-grid">
          {shown.map((r, i) => <RecCard key={r.id} rec={r} place={i} count={shown.length} active={r.id === focus} onClick={() => onPick(r.id)} />)}
        </div>
      ) : <p className="draft-rec-none">{t('draft.noResults')}</p>}
    </section>
  );
}
