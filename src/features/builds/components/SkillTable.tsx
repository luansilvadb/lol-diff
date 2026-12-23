// The skill taken at each level, 1 to 18.
import { useRef } from 'react';
import { useEntrance } from '../../../shared/hooks/useEntrance.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { skillTone } from '../skills.ts';

export function SkillTable({ levels, max }: { levels: string[]; max: string[] }) {
  const t = useT();
  const list = useRef<HTMLOListElement>(null);
  useEntrance(list, levels.join(), { items: 'strong', from: 'scale(0.5)', delay: 0.15 });
  return (
    <ol ref={list} className="skill-levels num" aria-label={t('loadout.perLevel')}>
      {levels.map((key, i) => (
        <li key={i} aria-label={`${t('champion.level', { n: i + 1 })}: ${key}`}>
          <strong className={skillTone(key, max)}>{key}</strong>
          {String(i + 1)}
        </li>
      ))}
    </ol>
  );
}
