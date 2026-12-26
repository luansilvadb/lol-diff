// What to buy next, as a suggestion: the starting items before the first purchase, then the next
// item with its reasons, the part already affordable and two other options to look at.
import { useRef, useState } from 'react';
import type { PlayingGame } from '../../../../core/live/types.ts';
import type { Build, ItemOption } from '../../../../core/recommendation/generatedTypes.ts';
import { useEntrance } from '../../../../shared/hooks/useEntrance.ts';
import type { Translator } from '../../../../shared/i18n/Translator.ts';
import { useT, useTranslator } from '../../../../shared/i18n/useT.ts';
import { WhyButton } from '../../../builds/index.ts';
import { ItemIcon, useGameData, type GameData } from '../../../database/index.ts';
import { focusOn } from '../../advice.ts';
import { fmtNum } from '../../format.ts';
import type { GameBuild } from '../../gameModel.ts';
import { reasonTexts } from '../../reasons.ts';
import { OptionItem } from './OptionItem.tsx';
import { SuggestionHead } from './SuggestionHead.tsx';

// Why this is the suggestion. The starting items have no reasons of their own: they are named.
function whyLines(t: Translator['t'], data: GameData, starting: boolean, starters: Build['starters'], focus: ItemOption | null): string[] {
  if (starting) return [starters.map((s) => `${s.count > 1 ? `${s.count} × ` : ''}${data.item(s.id)?.name ?? ''}`).join(', '), t('live.startersHint')];
  return focus ? reasonTexts(t, focus) : [t('live.doneHint')];
}

export function SuggestionCard({ game, data: model }: { game: PlayingGame; data: GameBuild }) {
  const t = useT();
  const { locale } = useTranslator();
  const data = useGameData();
  const [picked, setPicked] = useState<number | null>(null);
  const { starting, advice } = model;
  const { focus, others, suggested } = focusOn(advice, advice.state === 'item' ? picked : null);
  const reasons = whyLines(t, data, starting, model.build.starters, focus);
  const buy = focus?.buy && focus.missing > 0 ? focus.buy : null;
  const card = useRef<HTMLElement>(null);
  // Another item: what the card says about it comes in anew.
  useEntrance(card, focus?.id ?? advice.state, { first: false, items: '.lv-pick-head > *, .lv-why > *, .lv-option', from: 'translateX(-18px)' });
  return (
    <section ref={card} className="sup lv-card lv-pick" aria-label={t('live.pickLabel')}>
      {starting || !focus ? null : <WhyButton question={model.items.question} order={model.fullIds} item={focus.id} />}
      <SuggestionHead build={model.build} starting={starting} startersCost={model.startersCost} focus={focus} suggested={suggested} gold={game.me.gold} />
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
