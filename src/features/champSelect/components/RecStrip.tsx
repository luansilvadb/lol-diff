// The six best picks under the draft, for the lane and against whoever is known of the enemies.
import type { Role } from '../../../core/data/types.ts';
import type { CounterPick } from '../../../core/recommendation/generatedTypes.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { RecCard } from './RecCard.tsx';

export const SHOWN_RECS = 6;

interface Props { recs: CounterPick[]; focus: string | null; role: Role; opponent: string | null; onPick: (championId: string) => void }

export function RecStrip({ recs, focus, role, opponent, onPick }: Props) {
  const t = useT();
  const title = t('draft.recommendations');
  const lane = t(`role.${role}`);
  const shown = recs.slice(0, SHOWN_RECS);
  return (
    <section className="draft-recs" aria-label={title}>
      <div className="draft-recs-head">
        <h2 className="cap">{title}</h2>
        <span>{opponent ? t('draft.recsVs', { role: lane, enemy: opponent }) : t('draft.recsBlind', { role: lane })}</span>
      </div>
      {recs.length ? (
        <div className="draft-rec-grid">
          {shown.map((r, i) => <RecCard key={r.id} rec={r} place={i} count={shown.length} active={r.id === focus} onClick={() => onPick(r.id)} />)}
        </div>
      ) : <p className="draft-rec-none">{t('draft.noResults')}</p>}
    </section>
  );
}
