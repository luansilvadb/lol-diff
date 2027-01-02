// Everyone for the lane under the draft, best first with and against whoever is already in it, in a row
// that moves sideways. While nobody is in it they are only the most played, and are called that.
import * as m from 'motion/react-m';
import type { Role } from '../../../core/data/types.ts';
import type { CounterPick } from '../../../core/recommendation/generatedTypes.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { SideIcon } from '../../../shared/ui/icons.tsx';
import { useSideScroll } from '../hooks/useSideScroll.ts';
import { RecCard } from './RecCard.tsx';

interface Props { recs: CounterPick[]; focus: string | null; role: Role; onPick: (championId: string) => void }

export function RecStrip({ recs, focus, role, onPick }: Props) {
  const t = useT();
  const { row, back, next, page } = useSideScroll(recs.length, recs[0]?.id);
  const crossed = recs.some((r) => r.measured);
  const title = t(crossed ? 'draft.recommendations' : 'draft.mostPlayed');
  return (
    <section className="draft-recs" aria-label={title}>
      <div className="draft-recs-head">
        <h2 className="cap">{title}</h2>
        <span>{t(crossed ? 'draft.recsCrossed' : 'draft.recsBlind', { role: t(`role.${role}`) })}</span>
        <div className="draft-rec-sides">
          <button type="button" aria-label={t('draft.recsBack')} disabled={!back} onClick={() => page(-1)}><SideIcon side="back" /></button>
          <button type="button" aria-label={t('draft.recsNext')} disabled={!next} onClick={() => page(1)}><SideIcon side="next" /></button>
        </div>
      </div>
      {recs.length ? (
        <m.div ref={row} className="draft-rec-row" layoutScroll>
          {recs.map((r, i) => <RecCard key={r.id} rec={r} place={i} active={r.id === focus} onClick={() => onPick(r.id)} />)}
        </m.div>
      ) : <p className="draft-rec-none">{t('draft.noResults')}</p>}
    </section>
  );
}
