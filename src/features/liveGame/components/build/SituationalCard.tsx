// Items worth swapping in as the match asks for them, each with why and what it still takes.
import { useT, useTranslator } from '../../../../shared/i18n/useT.ts';
import { Ghost } from '../../../builds/index.ts';
import { ItemIcon, useGameData } from '../../../database/index.ts';
import { fmtNum } from '../../format.ts';
import type { GameBuild } from '../../gameModel.ts';
import { reasonTexts } from '../../reasons.ts';

export function SituationalCard({ data: model, explained }: { data: GameBuild; explained: boolean }) {
  const t = useT();
  const { locale } = useTranslator();
  const data = useGameData();
  const owned = new Set(model.owned);
  const items = model.situational;
  if (!items.length) return null;
  return (
    <section className="sup lv-card lv-situational">
      <div className="lv-card-head"><h2 className="cap">{t('build.situational')}</h2></div>
      <ul>
        {items.map((option) => {
          const { id } = option;
          const reasons = explained ? reasonTexts(t, option) : [];
          return (
            <li key={id}>
              <ItemIcon id={id} />
              <div className="lv-step-text" title={reasons.join('\n') || undefined}><strong>{data.item(id)?.name}</strong>{explained ? <span>{reasons.join(' · ')}</span> : <Ghost shape="line wide" />}</div>
              <span className="num">
                {owned.has(id) ? t('live.bought') : option.missing > 0 ? t('live.missingN', { n: fmtNum(locale, option.missing) }) : t('live.affordShort')}
              </span>
            </li>
          );
        })}
      </ul>
    </section>
  );
}
