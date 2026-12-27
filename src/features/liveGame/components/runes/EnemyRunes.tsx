// Every enemy's keystone, as the game tells it, and what it does; the lane opponent first.
import type { LivePlayer } from '../../../../core/live/types.ts';
import { useT } from '../../../../shared/i18n/useT.ts';
import { ChampIcon, RuneIcon, useGameData } from '../../../database/index.ts';
import { firstParagraph, plainText } from '../../format.ts';
import { useWholeBlocks } from '../../hooks/useWholeBlocks.ts';

export function EnemyRunes({ enemies, opponent }: { enemies: LivePlayer[]; opponent: string | null }) {
  const t = useT();
  const data = useGameData();
  const card = useWholeBlocks<HTMLElement>();
  const list = enemies.filter((e) => e.keystone).sort((a, b) => Number(b.name === opponent) - Number(a.name === opponent));
  return (
    <section ref={card} className="sup lv-card lv-enemy-runes">
      <h2 className="cap">{t('live.enemyRunes')}</h2>
      {list.length ? (
        <ul data-scroll>
          {list.map((e) => {
            const rune = data.rune(e.keystone);
            return (
              <li key={e.name} className={e.name === opponent ? 'opponent' : ''}>
                <ChampIcon id={e.championId} />
                <RuneIcon id={e.keystone} />
                <div className="lv-rune-text" title={plainText(rune?.description ?? '')}>
                  <strong>{`${data.champName(e.championId)}, ${rune?.name ?? ''}`}</strong>
                  {e.name === opponent ? <small className="lit">{t('live.yourOpponentShort')}</small> : null}
                  <p>{firstParagraph(rune?.description ?? '')}</p>
                </div>
              </li>
            );
          })}
        </ul>
      ) : <p className="lv-note">{t('live.noEnemyRunes')}</p>}
    </section>
  );
}
