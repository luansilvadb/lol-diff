// The account's figures over every game: the ones of the matches screen and the ones it has no
// room for (damage share, vision, recent form, streak).
import type { Analysis } from '../../../core/matches/analyzeGames.ts';
import { useT, useTranslator } from '../../../shared/i18n/useT.ts';
import type { Figures } from '../figures.ts';
import { oneDecimal, whole } from '../historyText.ts';

export function PerformanceFigures({ figures: f, analysis: a }: { figures: Figures; analysis: Analysis }) {
  const t = useT();
  const { locale } = useTranslator();
  const form = a.recent.games >= 5 && a.winrate !== null && a.recent.winrate !== null ? a.recent.winrate - a.winrate : null;
  const figure = (label: string, value: string, tone = '', wide = false) => (
    <div className={wide ? 'wide' : undefined}><dt>{label}</dt><dd className={`cap ${tone}`}>{value}</dd></div>
  );
  return (
    <section className="sup hs-box hs-numbers" aria-label={t('history.figures')}>
      <h2>{t('history.figures')}</h2>
      <dl className="num">
        {figure(t('history.games'), String(f.games))}
        {figure(t('player.winrate'), whole(f.winrate), (f.winrate ?? 0) >= 0.5 ? 'win' : 'loss')}
        {figure(t('history.kdaAvg'), oneDecimal(f.kda, locale))}
        {figure(t('history.csPerMin'), oneDecimal(f.csm, locale))}
        {figure(t('history.kp'), whole(f.kp))}
        {figure(t('history.dmgShare'), whole(a.share))}
        {figure(t('history.vpm'), a.vpm === null ? '—' : a.vpm.toLocaleString(locale))}
        {form === null ? null : figure(
          `${t('history.form')}, ${t(form >= 0 ? 'history.formUp' : 'history.formDown', { n: Math.abs(Math.round(form * 100)) })}`,
          whole(a.recent.winrate), form >= 0 ? 'win' : 'loss', true)}
        {a.streak && a.streak.n >= 2 ? figure(t('player.streak'),
          t(a.streak.win ? 'player.winsInRow' : 'player.lossesInRow', { n: a.streak.n }), a.streak.win ? 'win' : 'loss', true) : null}
      </dl>
    </section>
  );
}
