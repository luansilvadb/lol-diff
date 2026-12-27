// What to buy next, as a suggestion: the starting items before the first purchase, then the next
// item with its reasons, the part already affordable and two other options to look at.
import { useRef, useState } from 'react';
import type { PlayingGame } from '../../../../core/live/types.ts';
import type { Build, ItemOption } from '../../../../core/recommendation/generatedTypes.ts';
import { useEntrance } from '../../../../shared/hooks/useEntrance.ts';
import type { Translator } from '../../../../shared/i18n/Translator.ts';
import { useT } from '../../../../shared/i18n/useT.ts';
import { Ghost, Tuning, WhyButton, type Found } from '../../../builds/index.ts';
import { useGameData, type GameData } from '../../../database/index.ts';
import { focusOn } from '../../advice.ts';
import type { GameBuild } from '../../gameModel.ts';
import { reasonTexts } from '../../reasons.ts';
import { BuyNow } from './BuyNow.tsx';
import { OtherOptions } from './OtherOptions.tsx';
import { SuggestionHead } from './SuggestionHead.tsx';

// Why this is the suggestion. The starting items have no reasons of their own: they are named.
function whyLines(t: Translator['t'], data: GameData, starting: boolean, starters: Build['starters'], focus: ItemOption | null): string[] {
  if (starting) return [starters.map((s) => `${s.count > 1 ? `${s.count} × ` : ''}${data.item(s.id)?.name ?? ''}`).join(', '), t('live.startersHint')];
  return focus ? reasonTexts(t, focus) : [t('live.doneHint')];
}

export function SuggestionCard({ game, data: model, found }: { game: PlayingGame; data: GameBuild; found: Found }) {
  const t = useT();
  const data = useGameData();
  const [picked, setPicked] = useState<number | null>(null);
  const { starting, advice } = model;
  const { focus, others, suggested } = focusOn(advice, advice.state === 'item' ? picked : null);
  const reasons = whyLines(t, data, starting, model.build.starters, focus);
  const unexplained = !starting && !!focus && !found.reasons;
  const buy = focus?.buy && focus.missing > 0 ? focus.buy : null;
  const card = useRef<HTMLElement>(null);
  // Another item: what the card says about it comes in anew.
  useEntrance(card, focus?.id ?? advice.state, { first: false, items: '.lv-pick-head > *, .lv-why > *, .lv-option', from: 'translateX(-18px)' });
  return (
    <section ref={card} className="sup lv-card lv-pick" aria-label={t('live.pickLabel')}>
      {starting || !focus ? null : <WhyButton question={model.items.question} order={model.fullIds} item={focus.id} />}
      <SuggestionHead build={model.build} starting={starting} startersCost={model.startersCost} focus={focus} suggested={suggested} gold={game.me.gold} mark={<Tuning found={found} quiet />} />
      <div className="lv-why">
        {/* The two that weigh the most; hovering tells the rest. */}
        {unexplained ? <div><Ghost shape="line wide" count={2} /></div> : <ul title={reasons.join('\n')}>{reasons.slice(0, 2).map((r) => <li key={r}>{r}</li>)}</ul>}
        {buy ? <BuyNow part={buy} /> : null}
      </div>
      <OtherOptions options={others} state={advice.state} starting={starting} explained={found.reasons} onPick={setPicked} />
    </section>
  );
}
