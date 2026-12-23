// How the skill order is drawn: the ultimate stands out, the basics fade with their priority.

export type SkillTone = 'ult' | 'first' | 'second' | 'last';

export function skillTone(key: string, max: string[]): SkillTone {
  if (key === 'R') return 'ult';
  if (key === max[0]) return 'first';
  return key === max[1] ? 'second' : 'last';
}

// "Q, then W, then E"
export const priorityText = (max: string[], then: string) => max.join(then);
