// How to play against this enemy: what their keystone does and what their items call for.
import type { EnemyKeystone } from '../../../../core/recommendation/generatedTypes.ts';
import type { LivePlayer, PlayingGame } from '../../../../core/live/types.ts';
import { useT } from '../../../../shared/i18n/useT.ts';
import { ItemIcon, RuneIcon, useGameData } from '../../../database/index.ts';
import { enemyTips, itemStats } from '../../enemyStats.ts';
import { sentences } from '../../loadingText.ts';

export function EnemyAdvice({ player: p, game, keystone }: { player: LivePlayer; game: PlayingGame; keystone: EnemyKeystone | undefined }) {
  const t = useT();
  const data = useGameData();
  const rune = data.rune(keystone?.keystone);
  const tips = enemyTips(data, itemStats(data, p.items), game);
  // The item that says the most about where their gold went.
  const biggest = data.bought(p.items).sort((a, b) => (data.item(b)?.gold.total ?? 0) - (data.item(a)?.gold.total ?? 0))[0];
  return (
    <div className="lv-advice">
      <h3 className="cap">{t('live.playAgainst', { champ: p.championId ?? t('live.unknownChampion') })}</h3>
      <ul>
        {keystone?.watch && keystone.keystone ? (
          <li>
            <RuneIcon id={keystone.keystone} />
            <div>
              <strong>{rune?.name}{keystone.predicted ? <small title={t('rune.typicalHint')}>{t('rune.typical')}</small> : null}</strong>
              <p>{sentences(t(keystone.watch))}</p>
            </div>
          </li>
        ) : null}
        <li>
          {biggest ? <ItemIcon id={biggest} /> : <span className="lv-blank" />}
          <div>
            <strong>{t('live.itemsWord')}</strong>
            <p>{tips.length ? tips.map((k) => t(k)).join(' ') : t('enemy.noTips')}</p>
          </div>
        </li>
      </ul>
    </div>
  );
}
