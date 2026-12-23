// The suggested rune trees, by name, where the player took others.
import { useT } from '../../../../shared/i18n/useT.ts';
import { useGameData } from '../../../database/index.ts';
import type { PageCompare } from '../../types.ts';

export function TreeSuggestion({ trees: { primary, sub } }: { trees: PageCompare['trees'] }) {
  const t = useT();
  const data = useGameData();
  if (primary === null && sub === null) return null;
  const names = { main: data.rune(primary)?.name ?? '', sub: data.rune(sub)?.name ?? '' };
  const key = primary === null ? 'live.suggestedSubTree' : sub === null ? 'live.suggestedMainTree' : 'live.suggestedTrees';
  return <em>{t(key, names)}</em>;
}
