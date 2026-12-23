// Damage to champions of all ten players, the player's team on the left.
import { fmtGold } from '../../../shared/lib/format.ts';
import { useT, useTranslator } from '../../../shared/i18n/useT.ts';
import { FillBar } from '../../../shared/ui/motion/FillBar.tsx';
import { ChampIcon, useGameData } from '../../database/index.ts';
import type { PostTeam } from '../postGameModel.ts';

export function DamageBars({ teams }: { teams: PostTeam[] }) {
  const t = useT();
  const { locale } = useTranslator();
  const data = useGameData();
  const most = Math.max(1, ...teams.flatMap((team) => team.players.map((p) => p.detail?.dmg ?? 0)));
  return (
    <div className="pg-plot pg-damage num">
      {teams.map((team) => (
        <ul key={String(team.ally)} className={team.ally ? 'ally' : 'enemy'} aria-label={t(team.ally ? 'draft.allies' : 'draft.enemies')}>
          {team.players.map((p) => (
            <li key={p.key} className={p.me ? 'me' : ''}>
              <ChampIcon id={p.champ} size="xs" />
              <span className="pg-damage-name">{p.me ? t('draft.you') : data.champName(p.champ)}</span>
              <span className="pg-bar"><FillBar share={(p.detail?.dmg ?? 0) / most} /></span>
              <span className="pg-damage-value">{fmtGold(p.detail?.dmg ?? 0, locale)}</span>
            </li>
          ))}
        </ul>
      ))}
    </div>
  );
}
