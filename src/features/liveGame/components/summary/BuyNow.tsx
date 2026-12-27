// The part of the suggestion that the gold already pays for.
import type { Purchase } from '../../../../core/recommendation/generatedTypes.ts';
import { useT, useTranslator } from '../../../../shared/i18n/useT.ts';
import { ItemIcon, useGameData } from '../../../database/index.ts';
import { fmtNum } from '../../format.ts';

export function BuyNow({ part }: { part: Purchase }) {
  const t = useT();
  const { locale } = useTranslator();
  const data = useGameData();
  return (
    <div className="lv-buy">
      <ItemIcon id={part.id} />
      <div>
        <span>{t('live.buyAlready')}</span>
        <strong>{data.item(part.id)?.name}</strong> <span className="gold-text num">{fmtNum(locale, part.cost)}</span>
      </div>
    </div>
  );
}
