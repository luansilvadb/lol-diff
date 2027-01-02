// The suggestions beyond the six of the screen.
import type { CounterPick } from '../../../core/recommendation/generatedTypes.ts';
import { useTranslator } from '../../../shared/i18n/useT.ts';
import { fmtWinRate } from '../../../shared/lib/format.ts';
import { ChampIcon, useGameData } from '../../database/index.ts';

export function MoreCounters({ recs, onPick }: { recs: CounterPick[]; onPick: (championId: string) => void }) {
  const { t, locale } = useTranslator();
  const data = useGameData();
  if (!recs.length) return null;
  return (
    <section>
      <h3 className="sub">{t('draft.moreCounters')}</h3>
      <div className="chips">
        {recs.map((r) => (
          <button key={r.id} type="button" className="chip filter" onClick={() => onPick(r.id)}>
            <ChampIcon id={r.id} size="xs" />
            {data.champName(r.id)}
            {r.measured ? <strong className="num">{fmtWinRate(r.score, locale)}</strong> : null}
          </button>
        ))}
      </div>
    </section>
  );
}
