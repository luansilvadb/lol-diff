// The skill taken at each level, 1 to 18; in a match the next one is outlined.
import { useT } from '../../../shared/i18n/useT.ts';
import { skillTone } from '../skills.ts';

export function SkillTable({ levels, max, level = null }: { levels: string[]; max: string[]; level?: number | null }) {
  const t = useT();
  return (
    <ol className="skill-levels num" aria-label={t('loadout.perLevel')}>
      {levels.map((key, i) => (
        <li key={i} className={`${level !== null && i < level ? 'done' : ''} ${i === level ? 'next' : ''}`} aria-label={`${t('champion.level', { n: i + 1 })}: ${key}`}>
          <strong className={skillTone(key, max)}>{key}</strong>
          {String(i + 1)}
        </li>
      ))}
    </ol>
  );
}
