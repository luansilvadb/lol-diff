// Every enemy as a band of art and the chosen one (the lane opponent by default) in detail.
import { useRef } from 'react';
import type { PlayingGame } from '../../../../core/live/types.ts';
import { useEntrance } from '../../../../shared/hooks/useEntrance.ts';
import { useT } from '../../../../shared/i18n/useT.ts';
import { StageEmpty } from '../../../../shared/ui/StageEmpty.tsx';
import { byLane } from '../../laneRows.ts';
import type { LiveData } from '../../types.ts';
import { EnemyAdvice } from './EnemyAdvice.tsx';
import { EnemyHead } from './EnemyHead.tsx';
import { EnemyItems } from './EnemyItems.tsx';
import { EnemyStrip } from './EnemyStrip.tsx';
import { VersusList } from './VersusList.tsx';

interface Props { game: PlayingGame; data: LiveData; focus: string | null; onFocus: (name: string) => void }

export function EnemiesTab({ game, data: model, focus: focusName, onFocus }: Props) {
  const t = useT();
  const enemies = byLane(game.enemies);
  const focus = enemies.find((e) => e.name === focusName) || model.opp || enemies[0];
  const card = useRef<HTMLElement>(null);
  useEntrance(card, focus?.name, { first: false, items: '.lv-enemy-head > *, .lv-advice > *, .lv-enemy-cols > *', from: 'translateX(-18px)' });
  if (!focus) return <StageEmpty title={t('live.noEnemies')} hint={t('live.noEnemiesHint')} />;
  return (
    <div className="lv-enemies">
      <div className="lv-strips">
        {enemies.map((e) => <EnemyStrip key={e.name} player={e} selected={e === focus} onPick={() => onFocus(e.name)} />)}
      </div>
      <section ref={card} className="sup lv-card lv-enemy">
        <EnemyHead player={focus} opponent={model.opp?.name === focus.name} />
        <EnemyAdvice player={focus} game={game} keystone={model.guide.enemies.find((e) => e.championId === focus.championId)} />
        <div className="lv-enemy-cols">
          <VersusList me={game.me} other={focus} gameTime={game.gameTime} />
          <EnemyItems player={focus} />
        </div>
      </section>
    </div>
  );
}
