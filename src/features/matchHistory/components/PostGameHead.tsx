// The result in big letters, the match in a sentence and the player's figures next to the lane
// opponent's.
import { fmtDate, fmtMinutes, kdaRatio } from '../../../shared/lib/format.ts';
import { useT, useTranslator } from '../../../shared/i18n/useT.ts';
import { useGameData } from '../../database/index.ts';
import type { PostGame, PostPlayer } from '../postGameModel.ts';
import { fmtInt, slashKda } from '../postGameText.ts';
import { PostGameStat } from './PostGameStat.tsx';

export function PostGameHead({ match: m, waiting }: { match: PostGame; waiting: boolean }) {
  const t = useT();
  const { locale } = useTranslator();
  const data = useGameData();
  const result = m.remake ? 'history.remake' : m.win ? 'history.win' : 'history.loss';
  const role = m.pos ? `, ${t(`role.${m.pos}`).toLocaleLowerCase()}` : '';
  const minutes = Math.floor(m.duration / 60);
  const lasted = m.queue ? t('postgame.lasted', { queue: t(`queue.${m.queue}`), min: minutes }) : t('postgame.lastedNoQueue', { min: minutes });
  const kda = m.me?.kda ?? null;
  const figure = (p: PostPlayer | null | undefined, of: (p: PostPlayer) => string | null) => (p ? of(p) : null);
  const rival = (of: (p: PostPlayer) => string | null) => {
    const value = figure(m.opponent, of);
    return value === null ? null : `${data.champName(m.opponent?.champ)} ${value}`;
  };
  const kdaOf = (p: PostPlayer) => (p.kda ? slashKda(p.kda) : null);
  const csOf = (p: PostPlayer) => (p.cs === null ? null : String(p.cs));
  const goldOf = (p: PostPlayer) => (p.gold === null ? null : fmtInt(p.gold, locale));
  return (
    <section className="pg-result" aria-label={t('postgame.resultLabel')}>
      <div>
        <h1 className={`disp pg-title ${m.remake ? '' : m.win ? 'win' : 'loss'}`}>{t(result)}</h1>
        <p className="pg-line">
          {`${data.champName(m.champ)}${role}. `}
          <span title={fmtMinutes(m.duration)}>{lasted}</span>
          <span className="pg-date">{fmtDate(m.created, locale)}</span>
        </p>
      </div>
      <dl className="num pg-stats">
        <PostGameStat label={<>K/D/A{kda ? <span className="pg-ratio" title={t('postgame.ratio')}>{kdaRatio(kda.k, kda.d, kda.a, locale)}</span> : null}</>}
          value={figure(m.me, kdaOf)} rival={rival(kdaOf)} waiting={waiting} />
        <PostGameStat label="CS" value={figure(m.me, csOf)} rival={rival(csOf)} waiting={waiting} />
        <PostGameStat label={t('postgame.goldEarned')} value={figure(m.me, goldOf)} rival={rival(goldOf)} waiting={waiting} />
      </dl>
    </section>
  );
}
