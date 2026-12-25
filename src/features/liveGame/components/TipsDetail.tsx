// How the player plays with each ally: every tip, by champion.
import type { AllyTip } from '../../../core/recommendation/generatedTypes.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { RoleBadge } from '../../../shared/ui/RoleBadge.tsx';
import { ChampIcon, useGameData } from '../../database/index.ts';

export function TipsDetail({ allies }: { allies: AllyTip[] }) {
  const t = useT();
  const data = useGameData();
  return (
    <div className="ld-detail">
      <h3 className="ld-ally">{t('team.title')}</h3>
      <p className="muted small">{t('team.hint')}</p>
      {allies.map((a) => (
        <div className="ld-tip" key={a.championId}>
          <ChampIcon id={a.championId} size="sm" />
          <div>
            <h4>{data.champName(a.championId)}<RoleBadge role={a.role} /></h4>
            <ul className="tips">{a.tips.map((tip) => <li key={tip.key}>{t(tip.key, tip.params)}</li>)}</ul>
          </div>
        </div>
      ))}
    </div>
  );
}
