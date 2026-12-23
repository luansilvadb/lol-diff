// Items worth swapping in as the match asks for them, each with why and what it still takes.
import type { PlayingGame } from '../../../../core/live/types.ts';
import { useT, useTranslator } from '../../../../shared/i18n/useT.ts';
import { ItemIcon, useGameData } from '../../../database/index.ts';
import { optionFor } from '../../advice.ts';
import { fmtNum } from '../../format.ts';
import type { GameBuild } from '../../gameModel.ts';
import { reasonTexts } from '../../reasons.ts';

export function SituationalCard({ game, data: model }: { game: PlayingGame; data: GameBuild }) {
  const t = useT();
  const { locale } = useTranslator();
  const data = useGameData();
  const owned = new Set(model.owned);
  const items = model.build.situational.filter((e) => data.item(e.id));
  if (!items.length) return null;
  return (
    <section className="sup lv-card lv-situational">
      <div className="lv-card-head"><h2 className="cap">{t('build.situational')}</h2></div>
      <ul>
        {items.map(({ id }) => {
          const option = optionFor(data.db, game, model.build, id);
          const reasons = reasonTexts(t, option);
          return (
            <li key={id}>
              <ItemIcon id={id} />
              <div className="lv-step-text" title={reasons.join('\n') || undefined}><strong>{data.item(id)?.name}</strong><span>{reasons.join(' · ')}</span></div>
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
