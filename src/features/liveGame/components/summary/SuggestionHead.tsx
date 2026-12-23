// Which head the suggestion card shows: the starting items before the first purchase, the item in
// focus, or nothing left to buy.
import type { Build } from '../../../../core/engine/types.ts';
import { useT } from '../../../../shared/i18n/useT.ts';
import { ItemIcon, useGameData } from '../../../database/index.ts';
import { startersCost } from '../../gameModel.ts';
import type { Option } from '../../types.ts';
import { PickTop } from './PickTop.tsx';

interface Props {
  build: Build;
  starting: boolean;
  focus: Option | null;
  // The focus is the suggested item, not one picked among the other options.
  suggested: boolean;
  gold: number;
}

export function SuggestionHead({ build, starting, focus, suggested, gold }: Props) {
  const t = useT();
  const data = useGameData();
  if (starting) {
    const art = <div className="lv-starters">{build.starters.map((s) => <ItemIcon key={s.id} id={s.id} count={s.count} />)}</div>;
    return <PickTop art={art} kicker={t('live.suggestion')} title={t('live.starters')} cost={startersCost(data, build)} gold={gold} />;
  }
  const item = focus ? data.item(focus.id) : null;
  if (focus && item) {
    return <PickTop art={<ItemIcon id={focus.id} />} kicker={t(suggested ? 'live.suggestion' : 'live.otherOption')} title={item.name} cost={focus.cost} gold={gold} />;
  }
  return <PickTop art={null} kicker={t('live.suggestion')} title={t('live.doneTitle')} cost={null} gold={gold} />;
}
