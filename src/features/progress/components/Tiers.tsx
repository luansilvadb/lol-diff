// The same question by rank, around the line of the human builds.
import { useTranslator } from '../../../shared/i18n/useT.ts';
import { fmtSigned } from '../../../shared/lib/format.ts';
import { place, reachOf } from '../scale.ts';
import { spanText } from '../text.ts';
import type { TierRow } from '../tiers.ts';

// The least the bars are measured against, in wins in 100.
const REACH = 2;

export function Tiers({ rows }: { rows: TierRow[] }) {
  const { t, locale } = useTranslator();
  const reach = reachOf(REACH, rows.map((row) => row.wins));
  // A number that may as well be zero is not written: it would read as a win or a loss.
  const said = ({ verdict, wins }: TierRow) => (verdict === 'passes' || verdict === 'loses' ? fmtSigned(wins, locale, 1) : t(`progress.tier.${verdict}`));
  return (
    <section className="sup set-panel pr-card">
      <div className="pr-card-head">
        <h2 className="set-h2">{t('progress.tiers')}</h2>
        <span>{t('progress.unit')}</span>
      </div>
      <div className="pr-axis" aria-hidden="true"><span>{t('progress.human')}</span><span>{t('progress.engine')}</span></div>
      <ul className="pr-tiers">
        {rows.map((row) => (
          <li key={row.id} title={spanText(row, { t, locale })}>
            <span>{t(row.label)}</span>
            <div className="pr-line" aria-hidden="true">
              <i className={row.verdict} style={{ left: `${Math.min(50, place(row.wins, reach))}%`, width: `${Math.abs(place(row.wins, reach) - 50)}%` }} />
            </div>
            <strong className="num">{said(row)}</strong>
          </li>
        ))}
      </ul>
    </section>
  );
}
