// Which head the suggestion card shows: the starting items before the first purchase, the item in
// focus, or nothing left to buy.
import type { ReactNode } from 'react';
import type { Build, ItemOption } from '../../../../core/recommendation/generatedTypes.ts';
import { useT } from '../../../../shared/i18n/useT.ts';
import { ItemIcon, useGameData } from '../../../database/index.ts';
import { PickTop } from './PickTop.tsx';

interface Props {
  build: Build;
  starting: boolean;
  startersCost: number;
  focus: ItemOption | null;
  // The focus is the suggested item, not one picked among the other options.
  suggested: boolean;
  gold: number;
  // Says that another suggestion is being worked out.
  mark: ReactNode;
}

export function SuggestionHead({ build, starting, startersCost, focus, suggested, gold, mark }: Props) {
  const t = useT();
  const data = useGameData();
  const kicker = <>{t(suggested ? 'live.suggestion' : 'live.otherOption')} {mark}</>;
  if (starting) {
    const art = <div className="lv-starters">{build.starters.map((s) => <ItemIcon key={s.id} id={s.id} count={s.count} />)}</div>;
    return <PickTop art={art} kicker={kicker} title={t('live.starters')} cost={startersCost} gold={gold} />;
  }
  const item = focus ? data.item(focus.id) : null;
  if (focus && item) {
    return <PickTop art={<ItemIcon id={focus.id} />} kicker={kicker} title={item.name} cost={focus.cost} gold={gold} />;
  }
  return <PickTop art={null} kicker={kicker} title={t('live.doneTitle')} cost={null} gold={gold} />;
}
