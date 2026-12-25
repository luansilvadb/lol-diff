// Every enemy's keystone and how to play against it, the lane opponent first.
import type { EnemyKeystone } from '../../../../core/recommendation/generatedTypes.ts';
import { useT } from '../../../../shared/i18n/useT.ts';
import { ChampIcon, RuneIcon, useGameData } from '../../../database/index.ts';
import { useWholeBlocks } from '../../hooks/useWholeBlocks.ts';
import { sentences } from '../../loadingText.ts';

export function EnemyRunes({ enemies, opponent }: { enemies: EnemyKeystone[]; opponent: string | null }) {
  const t = useT();
  const data = useGameData();
  const card = useWholeBlocks<HTMLElement>();
  const list = enemies.filter((e) => e.keystone).sort((a, b) => Number(b.championId === opponent) - Number(a.championId === opponent));
  return (
    <section ref={card} className="sup lv-card lv-enemy-runes">
      <h2 className="cap">{t('live.enemyRunes')}</h2>
      {list.length ? (
        <ul data-scroll>
          {list.map((e) => (
            <li key={e.championId} className={e.championId === opponent ? 'opponent' : ''}>
              <ChampIcon id={e.championId} />
              <RuneIcon id={e.keystone} />
              <div className="lv-rune-text">
                <strong>{`${data.champName(e.championId)}, ${data.rune(e.keystone)?.name ?? ''}`}</strong>
                {e.championId === opponent ? <small className="lit">{t('live.yourOpponentShort')}</small> : null}
                {e.predicted ? <small title={t('rune.typicalHint')}>{t('rune.typical')}</small> : null}
                {e.watch ? <p>{sentences(t(e.watch))}</p> : null}
              </div>
            </li>
          ))}
        </ul>
      ) : <p className="lv-note">{t('live.noEnemies')}</p>}
    </section>
  );
}
