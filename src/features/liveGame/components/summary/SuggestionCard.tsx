// What to buy next, as a suggestion: the starting items before the first purchase, then the next
// item with its reasons, the part already affordable and two other options to look at.
import { useState } from 'react';
import type { PlayingGame } from '../../../../core/live/types.ts';
import { useT, useTranslator } from '../../../../shared/i18n/useT.ts';
import { ItemIcon, useGameData } from '../../../database/index.ts';
import { adviceFor, focusOn } from '../../advice.ts';
import { fmtNum } from '../../format.ts';
import { needsStarters, startersCost, type GameBuild } from '../../gameModel.ts';
import { reasonTexts } from '../../reasons.ts';
import { OptionItem } from './OptionItem.tsx';
import { PickTop } from './PickTop.tsx';

export function SuggestionCard({ game, data: model }: { game: PlayingGame; data: GameBuild }) {
  const t = useT();
  const { locale } = useTranslator();
  const data = useGameData();
  const [picked, setPicked] = useState<number | null>(null);
  const starting = needsStarters(data, game);
  const advice = adviceFor(data.db, game, model, starting);
  const { focus, others, suggested } = focusOn(advice, advice.state === 'item' ? picked : null);
  const item = focus ? data.item(focus.id) : null;
  const starters = model.build.starters;

  const top = starting ? (
    <PickTop art={<div className="lv-starters">{starters.map((s) => <ItemIcon key={s.id} id={s.id} count={s.count} />)}</div>}
      kicker={t('live.suggestion')} title={t('live.starters')} cost={startersCost(data, model.build)} gold={game.me.gold} />
  ) : focus && item ? (
    <PickTop art={<ItemIcon id={focus.id} />} kicker={t(suggested ? 'live.suggestion' : 'live.otherOption')} title={item.name} cost={focus.cost} gold={game.me.gold} />
  ) : <PickTop art={null} kicker={t('live.suggestion')} title={t('live.doneTitle')} cost={null} gold={game.me.gold} />;

  const reasons = starting
    ? [starters.map((s) => `${s.count > 1 ? `${s.count} × ` : ''}${data.item(s.id)?.name ?? ''}`).join(', '), t('live.startersHint')]
    : focus ? reasonTexts(t, focus) : [t('live.doneHint')];
  const buy = focus?.buy && focus.missing > 0 ? focus.buy : null;
  return (
    <section className="sup lv-card lv-pick" aria-label={t('live.pickLabel')}>
      {top}
      <div className="lv-why">
        {/* The two that weigh the most; hovering tells the rest. */}
        <ul title={reasons.join('\n')}>{reasons.slice(0, 2).map((r) => <li key={r}>{r}</li>)}</ul>
        {buy ? (
          <div className="lv-buy">
            <ItemIcon id={buy.id} />
            <div>
              <span>{t('live.buyAlready')}</span>
              <strong>{data.item(buy.id)?.name}</strong> <span className="gold-text num">{fmtNum(locale, buy.cost)}</span>
            </div>
          </div>
        ) : null}
      </div>
      {others.length ? (
        <div className="lv-others">
          <h3>{t(starting ? 'live.later' : advice.state === 'done' ? 'build.situational' : 'live.otherOptions')}</h3>
          <div>{others.map((o) => <OptionItem key={o.id} option={o} onPick={advice.state === 'item' ? () => setPicked(o.id) : undefined} />)}</div>
        </div>
      ) : null}
    </section>
  );
}
