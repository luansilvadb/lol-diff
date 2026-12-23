// The five other runes and the three shards of the player's page, the ones that differ from the
// suggestion with what it has instead.
import { useT } from '../../../../shared/i18n/useT.ts';
import { RuneIcon, useGameData } from '../../../database/index.ts';
import { firstParagraph, plainText } from '../../format.ts';
import type { RuneSlot } from '../../types.ts';

export function RuneRows({ runes, shards }: { runes: RuneSlot[]; shards: RuneSlot[] }) {
  const t = useT();
  const data = useGameData();
  return (
    <>
      <ul className="lv-runes">
        {runes.map(({ id, suggestion }) => {
          const rune = data.rune(id);
          const html = rune?.description ?? '';
          return (
            <li key={id} className={suggestion === null ? '' : 'differs'}>
              <RuneIcon id={id} />
              <div className="lv-rune-text" title={plainText(html)}><strong>{rune?.name ?? t('live.unknownRune')}</strong><span>{firstParagraph(html)}</span></div>
              {suggestion === null ? null : (
                <>
                  <span className="lv-suggested">{t('live.suggestionLabel')}<strong>{data.rune(suggestion)?.name}</strong></span>
                  <RuneIcon id={suggestion} />
                </>
              )}
            </li>
          );
        })}
      </ul>
      <ul className="lv-shards">
        {shards.map(({ id, suggestion }, i) => (
          <li key={`${id}-${i}`}>
            <RuneIcon id={id} />
            <span>{t(`shard.${id}`)}{suggestion === null ? null : <em>{t('live.suggestedShard', { name: t(`shard.${suggestion}`) })}</em>}</span>
          </li>
        ))}
      </ul>
    </>
  );
}
