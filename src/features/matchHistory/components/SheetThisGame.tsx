// What the player has in this game: score, farm, level, item gold, vision and items.
import { useT, useTranslator } from '../../../shared/i18n/useT.ts';
import { ItemIcon, useGameData } from '../../database/index.ts';
import { oneDecimal } from '../historyText.ts';
import { slashKda } from '../postGameText.ts';
import type { SheetPlayer } from '../types.ts';

export function SheetThisGame({ player: p, minutes }: { player: SheetPlayer; minutes: number | null }) {
  const t = useT();
  const { locale } = useTranslator();
  const data = useGameData();
  const s = p.scores;
  const items = data.bought(p.items);
  const figure = (label: string, value: string) => <div><dt>{label}</dt><dd className="cap">{value}</dd></div>;
  return (
    <section className="ficha-game" aria-label={t('player.thisGame')}>
      <h3>{t('player.thisGame')}</h3>
      <dl className="ficha-figures num">
        {figure('K/D/A', slashKda({ k: s.kills, d: s.deaths, a: s.assists }))}
        {figure(minutes ? t('player.csRate', { n: oneDecimal(s.creepScore / minutes, locale) }) : 'CS', String(s.creepScore))}
        {p.level ? figure(t('player.level'), String(p.level)) : null}
        {typeof p.itemGold === 'number' ? figure(t('live.itemGold'), p.itemGold.toLocaleString(locale)) : null}
        {figure(t('live.vision'), String(Math.round(s.wardScore)))}
      </dl>
      {items.length ? (
        <ul className="ficha-items">
          {items.map((id, i) => <li key={`${id}-${i}`}><ItemIcon id={id} /><span>{data.item(id)?.name}</span></li>)}
        </ul>
      ) : <p className="ficha-soft">{t('player.noItems')}</p>}
    </section>
  );
}
