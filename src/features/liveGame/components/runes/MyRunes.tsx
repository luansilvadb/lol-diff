// The player's rune page, as the game tells it: the keystone, the trees, the other runes and the
// spells, each against the suggestion when one was worked out for this match, and the button that
// saves the suggested page in the client.
import type { PlayingGame } from '../../../../core/live/types.ts';
import { useService, useStore } from '../../../../shared/hooks/services.tsx';
import { useT } from '../../../../shared/i18n/useT.ts';
import { useExports, type Found } from '../../../builds/index.ts';
import { ClientService } from '../../../client/index.ts';
import { useGameData } from '../../../database/index.ts';
import { wantedRunes, type GameBuild } from '../../gameModel.ts';
import { useWholeBlocks } from '../../hooks/useWholeBlocks.ts';
import { comparePage } from '../../runeCompare.ts';
import { MyKeystone } from './MyKeystone.tsx';
import { RuneRows } from './RuneRows.tsx';
import { SpellsRow } from './SpellsRow.tsx';

export function MyRunes({ game, data: model, found }: { game: PlayingGame; data: GameBuild | null; found: Found }) {
  const t = useT();
  const data = useGameData();
  const exports = useExports();
  const connected = useStore(useService(ClientService).store).lcu.connected;
  const card = useWholeBlocks<HTMLElement>();
  const rec = wantedRunes(model);
  const mine = game.me.runes?.selectedPerkIds.length ? game.me.runes : null;
  // Without the player's page, the suggested one is shown as it is.
  const page = mine ?? rec;
  const shown = comparePage(rec ?? page, page);
  if (!page || !shown) return <section ref={card} className="sup lv-card lv-my-runes"><h2 className="cap">{t('live.yourRunes')}</h2><p className="lv-note">{t('live.noRunes')}</p></section>;
  const build = rec && model ? model.build : null;
  return (
    <section ref={card} className="sup lv-card lv-my-runes" title={rec?.reasons.map((k) => t(k)).join('\n') || undefined}>
      {/* Everything but the button, which stays on screen when a short window makes this scroll. */}
      <div className="lv-runes-body" data-scroll>
        <h2 className="cap">{t('live.yourRunes')}</h2>
        <MyKeystone shown={shown} page={page} judged={!!rec} unread={!mine} suggestedName={data.rune(shown.keystone.suggestion)?.name ?? ''} />
        <RuneRows runes={shown.runes} shards={shown.shards} />
        <SpellsRow spells={build?.spells ?? null} current={game.me.spells} />
      </div>
      {build ? (
        <div className="lv-apply">
          <button type="button" className="btn" disabled={!connected || found.again} onClick={() => { void exports.runes(build); }}>{t('live.applyRunes')}</button>
          <span>{t(connected ? 'live.applyNote' : 'build.needClient')}</span>
        </div>
      ) : null}
    </section>
  );
}
