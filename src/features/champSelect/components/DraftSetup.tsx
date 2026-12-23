// The champion's starting items, runes and spells, compared with what is set in the client,
// with the keystone tip and the lane opponent's typical keystone (details window).
import type { RuneGuide } from '../../../core/engine/runes.ts';
import type { Build } from '../../../core/engine/types.ts';
import { useService, useStore } from '../../../shared/hooks/services.tsx';
import { useT } from '../../../shared/i18n/useT.ts';
import { LoadoutPanels } from '../../builds/index.ts';
import { ClientService } from '../../client/index.ts';
import { ItemIcon, useGameData } from '../../database/index.ts';
import type { DraftModel, Member } from '../types.ts';

interface Props { build: Build; guide: RuneGuide; model: DraftModel; me: Member | undefined }

export function DraftSetup({ build, guide, model, me }: Props) {
  const t = useT();
  const data = useGameData();
  const { draft } = useStore(useService(ClientService).store);
  const current = model.live && draft && me ? { runes: draft.myRunes, spells: me.spells || null } : null;
  return (
    <section className="draft-setup">
      <h3 className="sub">{t('draft.setup')}</h3>
      <p className="muted small">{t('draft.setupHint', { champion: data.champName(build.championId) })}</p>
      <div className="draft-starters">
        <span className="muted">{t('build.start')}</span>
        <div className="build-strip">{build.starters.map((s) => <ItemIcon key={s.id} id={s.id} size="sm" count={s.count} />)}</div>
      </div>
      <LoadoutPanels build={build} current={current} parts={['runes', 'spells']} guide={guide} />
    </section>
  );
}
