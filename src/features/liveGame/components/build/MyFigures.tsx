// The player's own figures: gold, KDA, CS and vision, and their history on this champion.
import type { ReactNode } from 'react';
import type { PlayingGame } from '../../../../core/live/types.ts';
import { useT, useTranslator } from '../../../../shared/i18n/useT.ts';
import { Counter } from '../../../../shared/ui/motion/Counter.tsx';
import { RecordChip } from '../../../matchHistory/index.ts';
import { csPerMinute, fmtDec, fmtNum, fmtRatio, shortKda } from '../../format.ts';

export function MyFigures({ game, enemyId }: { game: PlayingGame; enemyId: string | null }) {
  const t = useT();
  const { locale } = useTranslator();
  const me = game.me;
  const s = me.scores;
  const rolling = (value: number) => <Counter value={value} format={(v) => fmtNum(locale, v)} />;
  const figures: [string, ReactNode, string][] = [
    [t('live.goldInHand'), rolling(me.gold), t('live.inItems', { n: fmtNum(locale, me.itemGold) })],
    ['K/D/A', shortKda(s), t('live.kdaRatio', { n: fmtRatio(locale, s) })],
    [t('live.cs'), rolling(s.creepScore), t('live.perMin', { n: fmtDec(locale, csPerMinute(s.creepScore, game.gameTime)) })],
    [t('live.vision'), rolling(s.wardScore), ''],
  ];
  return (
    <section className="sup lv-card lv-figures">
      <div className="lv-card-head"><h2 className="cap">{t('live.yourFigures')}</h2><RecordChip championId={me.championId} enemyId={enemyId} /></div>
      <dl className="num">
        {figures.map(([label, value, sub]) => (
          <div key={label}><dt>{label}</dt><dd className="cap">{value}</dd>{sub ? <dd>{sub}</dd> : null}</div>
        ))}
      </dl>
    </section>
  );
}
