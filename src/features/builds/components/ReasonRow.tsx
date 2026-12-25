// One item with its price, the stats that matter for this champion and the reasons for it.
import type { BuildItem } from '../../../core/recommendation/generatedTypes.ts';
import { useTranslator } from '../../../shared/i18n/useT.ts';
import { ItemIcon, useGameData } from '../../database/index.ts';

export function ReasonRow({ entry }: { entry: BuildItem }) {
  const { t, locale } = useTranslator();
  const data = useGameData();
  const it = data.item(entry.id);
  if (!it) return null;
  const lines = (entry.reasons || []).map((r) => t(r.key, r.params));
  if (entry.stats?.length) lines.unshift(t('build.keyStats', { stats: entry.stats.map((s) => t(`stat.${s}`)).join(', ') }));
  return (
    <li className="cp-reason">
      <ItemIcon id={it.id} />
      <div>
        <strong>{it.name}</strong> <span className="num cp-gold">{it.gold.total.toLocaleString(locale)}</span>
        {lines.map((line, i) => <p key={i}>{line}</p>)}
      </div>
    </li>
  );
}
