// The ability to level next, with a nudge when a point is waiting, and the points in each one.
import { useRef } from 'react';
import type { Build } from '../../../../core/engine/types.ts';
import type { PlayingGame } from '../../../../core/live/types.ts';
import { useBump } from '../../../../shared/hooks/useBump.ts';
import { useT } from '../../../../shared/i18n/useT.ts';
import { useGameData, type UiChampion } from '../../../database/index.ts';
import { nextSkill } from '../../gameModel.ts';
import { SkillPoint } from './SkillPoint.tsx';

const KEYS = ['Q', 'W', 'E', 'R'];

// The points in each ability.
function SkillPoints({ spells, levels }: { spells: UiChampion['spells']; levels: Record<string, number> | null }) {
  const data = useGameData();
  return (
    <ul>
      {KEYS.map((k) => {
        const s = spells.find((x) => x.key === k);
        return (
          <SkillPoint key={k} slot={k} name={s?.name} icon={s ? data.asset(s.icon) : undefined} points={levels ? levels[k] || 0 : null} />
        );
      })}
    </ul>
  );
}

export function SkillTile({ build, game }: { build: Build; game: PlayingGame }) {
  const t = useT();
  const data = useGameData();
  const next = nextSkill(build, game);
  const spells = data.champ(game.me.championId)?.spells ?? [];
  const spell = next ? spells.find((s) => s.key === next.key) : undefined;
  const levels = game.me.abilities;
  const known = !!levels && Object.keys(levels).length > 0;
  const pending = known && game.me.level > KEYS.reduce((s, k) => s + (levels[k] || 0), 0);
  const key = useRef<HTMLElement>(null);
  useBump(key, next ? next.level : null);
  return (
    <section className="sup lv-card lv-skill" aria-label={t('live.nextSkill')}>
      <div className="lv-skill-head">
        {spell ? <img src={data.asset(spell.icon)} alt="" /> : null}
        <div>
          <span>{next ? t(pending ? 'live.skillFree' : 'live.skillAt', { level: next.level }) : t('live.nextSkill')}</span>
          <h2 className="cap">{next ? spell?.name ?? next.key : t('live.skillsDone')}</h2>
        </div>
        {next ? <strong ref={key} className="lv-key cap">{next.key}</strong> : null}
      </div>
      <SkillPoints spells={spells} levels={known ? levels : null} />
    </section>
  );
}
