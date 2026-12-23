// The player's rune page: the keystone and how to use it (and the suggested one, when it is
// another), the trees and the other runes against the suggestion, the spells, and the button that
// saves the suggested page in the client.
import type { PlayingGame } from '../../../../core/live/types.ts';
import { useService, useStore } from '../../../../shared/hooks/services.tsx';
import { useT } from '../../../../shared/i18n/useT.ts';
import { useExports } from '../../../builds/index.ts';
import { ClientService } from '../../../client/index.ts';
import { RuneIcon, useGameData } from '../../../database/index.ts';
import { sentences } from '../../loadingText.ts';
import { comparePage } from '../../runeCompare.ts';
import type { LiveData } from '../../types.ts';
import { RuneRows } from './RuneRows.tsx';
import { SpellsRow } from './SpellsRow.tsx';
import { TreeSuggestion } from './TreeSuggestion.tsx';

export function MyRunes({ game, data: model }: { game: PlayingGame; data: LiveData }) {
  const t = useT();
  const data = useGameData();
  const exports = useExports();
  const connected = useStore(useService(ClientService).store).lcu.connected;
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
  const verdict = !read ? t('live.runesUnread') : differences === 0 ? t('loadout.match') : t(differences === 1 ? 'live.runeDiffOne' : 'live.runeDiff', { n: differences });
  return (
    <section className="sup lv-card lv-my-runes" title={rec.reasons.map((k) => t(k)).join('\n') || undefined}>
      <h2 className="cap">{t('live.yourRunes')}</h2>
      <div className="lv-keystone">
        <RuneIcon id={keystone.id} />
        <div>
          <strong className="cap">{data.rune(keystone.id)?.name}</strong>
          <span>{t('live.runeTrees', { main: data.rune(page.primaryStyleId)?.name ?? '', sub: data.rune(page.subStyleId)?.name ?? '' })}</span>
          {keystone.suggestion === null ? null : <em>{t('live.suggestedShard', { name: suggestedName })}</em>}
          <TreeSuggestion trees={shown.trees} />
        </div>
        <span className="lv-verdict">{verdict}</span>
      </div>
      {tip ? <div className="lv-howto"><h4>{t('live.howTo')}</h4><p>{sentences(t(tip.use))}</p></div> : null}
      {suggestedTip ? (
        <div className="lv-howto suggested"><h4>{t('live.howToSuggested', { name: suggestedName })}</h4><p>{sentences(t(suggestedTip.use))}</p></div>
      ) : null}
      <RuneRows runes={shown.runes} shards={shown.shards} />
      <SpellsRow spells={build.spells} current={game.me.spells} />
      <div className="lv-apply">
        <button type="button" className="btn" disabled={!connected} onClick={() => { void exports.runes(build); }}>{t('live.applyRunes')}</button>
        <span>{t(connected ? 'live.applyNote' : 'build.needClient')}</span>
      </div>
    </section>
  );
}
