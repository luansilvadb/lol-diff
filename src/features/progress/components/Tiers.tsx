// Confidence within each rank, from those answered to those still measured.
import { useTranslator } from '../../../shared/i18n/useT.ts';
import { cx } from '../../../shared/lib/format.ts';
import { scoreText } from '../text.ts';
import type { TierRow } from '../tiers.ts';

export function Tiers({ rows }: { rows: TierRow[] }) {
  const { t } = useTranslator();
  return (
    <section className="sup set-panel pr-card">
      <h2 className="set-h2 pr-card-head">{t('progress.tiers')}</h2>
      <ul className="pr-tiers">
        {rows.map((row) => {
          const width = row.verdict === 'passes' ? 100 : row.confidence ?? 0;
          const label = row.confidence === null ? t('progress.still') : scoreText(row.confidence, t);
          return (
            <li key={row.id}>
              <span>{t(row.label)}</span>
              <div className={`pr-tier-score ${row.verdict}`} aria-hidden="true">
                {row.confidence === null ? null : <i style={{ width: `${width}%` }} />}
              </div>
              <strong className={cx('num', row.verdict === 'passes' && 'passes')}>{label}</strong>
            </li>
          );
        })}
      </ul>
    </section>
  );
}
