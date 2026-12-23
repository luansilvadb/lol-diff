// The player's rune page: the keystone and how to use it (and the suggested one, when it is
// another), the trees and the other runes against the suggestion, the spells, and the button that
// saves the suggested page in the client.
import type { PlayingGame } from '../../../../core/live/types.ts';
import { useService, useStore } from '../../../../shared/hooks/services.tsx';
import { useT } from '../../../../shared/i18n/useT.ts';
import { cx } from '../../../../shared/lib/format.ts';
import { useExports } from '../../../builds/index.ts';
import { ClientService } from '../../../client/index.ts';
import { RuneIcon, useGameData } from '../../../database/index.ts';
import { useWholeBlocks } from '../../hooks/useWholeBlocks.ts';
import { comparePage } from '../../runeCompare.ts';
import type { LiveData } from '../../types.ts';
import { KeystoneHowTo } from './KeystoneHowTo.tsx';
import { RuneRows } from './RuneRows.tsx';
import { SpellsRow } from './SpellsRow.tsx';
import { TreeSuggestion } from './TreeSuggestion.tsx';

// From this length on a keystone name takes a second line beside the verdict.
const LONG_NAME = 23;

export function MyRunes({ game, data: model }: { game: PlayingGame; data: LiveData }) {
  const t = useT();
  const data = useGameData();
  const exports = useExports();
  const connected = useStore(useService(ClientService).store).lcu.connected;
  const card = useWholeBlocks<HTMLElement>();
  const { build, guide } = model;
  const rec = build.runes;
  if (!rec) return null;
  const read = comparePage(rec, game.me.runes);
  // Without the player's page, the suggested one is shown as it is.
  const page = read && game.me.runes ? game.me.runes : rec;
  const shown = read ?? comparePage(rec, rec);
  if (!shown) return null;
  const { keystone, differences } = shown;
  const tip = guide.tips[keystone.id];
  const suggestedTip = keystone.suggestion === null ? undefined : guide.tips[keystone.suggestion];
  const suggestedName = data.rune(keystone.suggestion)?.name ?? '';
  const name = data.rune(keystone.id)?.name ?? '';
  const verdict = !read ? t('live.runesUnread') : differences === 0 ? t('loadout.match') : t(differences === 1 ? 'live.runeDiffOne' : 'live.runeDiff', { n: differences });
  return (
    <section ref={card} className="sup lv-card lv-my-runes" title={rec.reasons.map((k) => t(k)).join('\n') || undefined}>
      {/* Everything but the button, which stays on screen when a short window makes this scroll. */}
      <div className="lv-runes-body" data-scroll>
        <h2 className="cap">{t('live.yourRunes')}</h2>
        <div className="lv-keystone">
          <RuneIcon id={keystone.id} />
          <div>
            <strong className={cx('cap', name.length >= LONG_NAME && 'long')}>{name}</strong>
            <span>{t('live.runeTrees', { main: data.rune(page.primaryStyleId)?.name ?? '', sub: data.rune(page.subStyleId)?.name ?? '' })}</span>
            {keystone.suggestion === null ? null : <em>{t('live.suggestedShard', { name: suggestedName })}</em>}
            <TreeSuggestion trees={shown.trees} />
          </div>
          <span className="lv-verdict">{verdict}</span>
        </div>
        <KeystoneHowTo use={tip?.use ?? null} suggested={suggestedTip ? { name: suggestedName, use: suggestedTip.use } : null} />
        <RuneRows runes={shown.runes} shards={shown.shards} />
        <SpellsRow spells={build.spells} current={game.me.spells} />
      </div>
      <div className="lv-apply">
        <button type="button" className="btn" disabled={!connected} onClick={() => { void exports.runes(build); }}>{t('live.applyRunes')}</button>
        <span>{t(connected ? 'live.applyNote' : 'build.needClient')}</span>
      </div>
    </section>
  );
}
