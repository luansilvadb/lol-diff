// The keystone of the player's page: its name and trees, what is suggested instead and the verdict
// on the whole page.
import type { RunePage } from '../../../../core/lcu/types.ts';
import type { LiveRunePage } from '../../../../core/live/types.ts';
import type { Translator } from '../../../../shared/i18n/Translator.ts';
import { useT } from '../../../../shared/i18n/useT.ts';
import { cx } from '../../../../shared/lib/format.ts';
import { RuneIcon, useGameData } from '../../../database/index.ts';
import type { PageCompare } from '../../types.ts';
import { TreeSuggestion } from './TreeSuggestion.tsx';

// From this length on a keystone name takes a second line beside the verdict.
const LONG_NAME = 23;

interface Props {
  shown: PageCompare;
  page: RunePage | LiveRunePage;
  // There is a suggestion for this match to hold it against.
  judged: boolean;
  // The game gave no page to judge.
  unread: boolean;
  suggestedName: string;
}

function verdict(t: Translator['t'], unread: boolean, differences: number) {
  if (unread) return t('live.runesUnread');
  if (differences === 0) return t('loadout.match');
  return t(differences === 1 ? 'live.runeDiffOne' : 'live.runeDiff', { n: differences });
}

export function MyKeystone({ shown: { keystone, trees, differences }, page, judged, unread, suggestedName }: Props) {
  const t = useT();
  const data = useGameData();
  const name = data.rune(keystone.id)?.name ?? '';
  return (
    <div className="lv-keystone">
      <RuneIcon id={keystone.id} />
      <div>
        <strong className={cx('cap', name.length >= LONG_NAME && 'long')}>{name}</strong>
        <span>{t('live.runeTrees', { main: data.rune(page.primaryStyleId)?.name ?? '', sub: data.rune(page.subStyleId)?.name ?? '' })}</span>
        {keystone.suggestion === null ? null : <em>{t('live.suggestedShard', { name: suggestedName })}</em>}
        <TreeSuggestion trees={trees} />
      </div>
      {judged ? <span className="lv-verdict">{verdict(t, unread, differences)}</span> : null}
    </div>
  );
}
