// The skill taken at each level, 1 to 18.
import { useT } from '../../../shared/i18n/useT.ts';
import { skillTone } from '../skills.ts';

export function SkillTable({ levels, max }: { levels: string[]; max: string[] }) {
  const t = useT();
  return (
    <ol className="skill-levels num" aria-label={t('loadout.perLevel')}>
      {levels.map((key, i) => (
        <li key={i} aria-label={`${t('champion.level', { n: i + 1 })}: ${key}`}>
          <strong className={skillTone(key, max)}>{key}</strong>
          {String(i + 1)}
        </li>
      ))}
    </ol>
  );
}
