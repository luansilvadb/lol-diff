// The champions the player uses most, how they play and in which roles.
import { useT, useTranslator } from '../../../shared/i18n/useT.ts';
import { ChampIcon, useGameData } from '../../database/index.ts';
import { count, traitParams, whole } from '../historyText.ts';
import type { SheetStats } from '../sheetModel.ts';

export function SheetProfile({ stats, self }: { stats: SheetStats; self: boolean }) {
  const t = useT();
  const { locale } = useTranslator();
  const data = useGameData();
  // The account's own traits speak to it; another player's only state the figure.
  const trait = ({ key, value }: SheetStats['traits'][number]) => {
    const params = traitParams(value, locale);
    if (self) return `${t(key)}: ${t(`${key}Hint`, params)}`;
    return key === 'style.oneTrick' ? t(`player.${key}`, params) : `${t(key)}: ${t(`player.${key}`, params)}`;
  };
  const roles = stats.roles.map((r) => t('player.roleItem', {
    role: t(`role.${r.key}`), games: count(r.games, 'history.gamesOne', 'history.gamesMany', t), pct: whole(r.winrate),
  })).join('; ');
  return (
    <div className="ficha-left">
      <section aria-label={t('player.champions')}>
        <h3>{t('player.champions')}</h3>
        <ul className="ficha-champs num">
          {stats.champions.map((c) => (
            <li key={c.id}>
              <span className="ficha-face" aria-hidden="true"><ChampIcon id={c.id} size="xs" /></span>
              <strong>{data.champName(c.id)}</strong>
              <span>{count(c.games, 'history.gamesOne', 'history.gamesMany', t)}</span>
              <strong className={(c.winrate ?? 0) === 0.5 ? undefined : (c.winrate ?? 0) > 0.5 ? 'win' : 'loss'}>{whole(c.winrate)}</strong>
            </li>
          ))}
        </ul>
      </section>
      <section aria-label={t('history.style')}>
        <h3>{t('history.style')}</h3>
        <ul className="ficha-traits">
          {stats.traits.map((x) => <li key={x.key}>{trait(x)}</li>)}
          {stats.traits.length ? null : <li>{t('history.styleNeedsGames')}</li>}
        </ul>
        <p className="ficha-soft">{roles ? t('player.roleLine', { list: roles }) : t('player.noRole')}</p>
      </section>
    </div>
  );
}
