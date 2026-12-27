// One of the other options: the item, why in a line and the gold it still takes. With onPick it
// takes the card's place.
import type { ItemOption } from '../../../../core/recommendation/generatedTypes.ts';
import { useT, useTranslator } from '../../../../shared/i18n/useT.ts';
import { Ghost } from '../../../builds/index.ts';
import { ItemIcon, useGameData } from '../../../database/index.ts';
import { fmtNum } from '../../format.ts';
import { reasonTexts, shortReason } from '../../reasons.ts';

export function OptionItem({ option, explained, onPick }: { option: ItemOption; explained: boolean; onPick?: () => void }) {
  const t = useT();
  const { locale } = useTranslator();
  const data = useGameData();
  const reasons = reasonTexts(t, option);
  const body = (
    <>
      <ItemIcon id={option.id} />
      <span className="lv-option-text">
        <strong>{data.item(option.id)?.name}</strong>
        {/* Whole on hover, with whatever else speaks for the item. */}
        {explained ? <span>{shortReason(t, option)}</span> : <Ghost shape="line" />}
      </span>
      <span className="lv-option-cost num">
        {option.missing > 0 ? <>{t('live.missingWord')}<strong className="cap">{fmtNum(locale, option.missing)}</strong></> : <strong className="cap">{t('live.affordShort')}</strong>}
      </span>
    </>
  );
  const title = (explained && reasons.join('\n')) || undefined;
  return onPick
    ? <button type="button" className="lv-option" title={title} onClick={onPick}>{body}</button>
    : <div className="lv-option" title={title}>{body}</div>;
}
