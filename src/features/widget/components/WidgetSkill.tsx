// The ability to level next: its level, name and key.
import type { PlayingGame } from '../../../core/live/types.ts';
import type { NextSkill } from '../../../core/recommendation/generatedTypes.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { useGameData } from '../../database/index.ts';

export function WidgetSkill({ game, skill }: { game: PlayingGame; skill: NextSkill | null }) {
  const t = useT();
  const data = useGameData();
  const champ = data.champ(game.me.championId);
  if (!skill || !champ) return null;
  const spell = skill.key === 'R' ? champ.spells[3] : champ.spells.find((s) => s.key === skill.key);
  return (
    <div className="w-row">
      {spell ? <img className="w-spell" src={data.asset(spell.icon)} alt="" /> : null}
      <div className="w-row-text">{t('overlay.nextSkill', { level: skill.level, name: spell?.name ?? skill.key })}</div>
      <strong className="w-key cap">{skill.key}</strong>
    </div>
  );
}
