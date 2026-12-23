// What the player bought and when, as the app recorded it: finished items and boots.
import type { HistoryEntry } from '../../../core/history/types.ts';
import { fmtMinutes } from '../../../shared/lib/format.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { ItemIcon } from '../../database/index.ts';

// Three across as long as two rows do; more purchases get more columns.
const columns = (n: number) => (n <= 6 ? 'cols-3' : n <= 8 ? 'cols-4' : 'many');

export function PostGameBuys({ record }: { record: HistoryEntry | null }) {
  const t = useT();
  const buys = record?.purchases ?? [];
  return (
    <section className="sup pg-buys" aria-label={t('postgame.buys')}>
      <h2>{t('postgame.buys')}</h2>
      {buys.length ? (
        <ol className={`num ${columns(buys.length)}`}>
          {buys.map((p, i) => (
            <li key={i}>
              <ItemIcon id={p.id} />
              <span title={fmtMinutes(p.t)}>{t('postgame.buyAt', { n: Math.floor(p.t / 60) })}</span>
            </li>
          ))}
        </ol>
      ) : <p>{t(record ? 'postgame.noBuys' : 'postgame.noRecord')}</p>}
    </section>
  );
}
