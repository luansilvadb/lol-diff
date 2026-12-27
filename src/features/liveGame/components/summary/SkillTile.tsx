// The ability to level next and the points in each one.
import type { PlayingGame } from '../../../../core/live/types.ts';
import type { NextSkill } from '../../../../core/recommendation/generatedTypes.ts';
import { useT } from '../../../../shared/i18n/useT.ts';
import { useGameData, type UiChampion } from '../../../database/index.ts';
import { SkillHead } from './SkillHead.tsx';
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

// The points spent in each ability and whether one is waiting: neither while the game does not say.
function spentBy({ abilities, level }: PlayingGame['me']) {
  if (!abilities || !Object.keys(abilities).length) return { levels: null, pending: false };
  return { levels: abilities, pending: level > KEYS.reduce((sum, k) => sum + (abilities[k] || 0), 0) };
}

interface Props { next: NextSkill | null | undefined; waiting: boolean; game: PlayingGame }

export function SkillTile({ next, waiting, game }: Props) {
  const t = useT();
  const spells = useGameData().champ(game.me.championId)?.spells ?? [];
  const { levels, pending } = spentBy(game.me);
  return (
    <section className="sup lv-card lv-skill" aria-label={t('live.nextSkill')}>
      <SkillHead next={next} waiting={waiting} spell={next ? spells.find((s) => s.key === next.key) : undefined} pending={pending} />
      <SkillPoints spells={spells} levels={levels} />
    </section>
  );
}
