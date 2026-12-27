// The champion's starting items, runes and spells, compared with what is set in the client
// (details window).
import type { Build } from '../../../core/recommendation/generatedTypes.ts';
import { useService, useStore } from '../../../shared/hooks/services.tsx';
import { useT } from '../../../shared/i18n/useT.ts';
import { Ghost, LoadoutPanels, Tuning, type Found } from '../../builds/index.ts';
import { ClientService } from '../../client/index.ts';
import { ItemIcon } from '../../database/index.ts';
import type { DraftModel, Member } from '../types.ts';

interface Props { build: Build | null; found: Found; model: DraftModel; me: Member | undefined }

export function DraftSetup({ build, found, model, me }: Props) {
  const t = useT();
  const { draft } = useStore(useService(ClientService).store);
  const current = model.live && draft && me ? { runes: draft.myRunes, spells: me.spells || null } : null;
  return (
    <section className="draft-setup">
      <div className="draft-setup-head"><h3 className="sub">{t('draft.setup')}</h3><Tuning found={found} /></div>
      {found.failed ? null : (
        <>
          <div className="draft-starters">
            <span className="muted">{t('build.start')}</span>
            <div className="build-strip">
              {build && found.items ? build.starters.map((s) => <ItemIcon key={s.id} id={s.id} size="sm" count={s.count} />) : <Ghost shape="item-icon sm" count={2} />}
            </div>
          </div>
          <LoadoutPanels build={build} found={found} current={current} parts={['runes', 'spells']} />
        </>
      )}
    </section>
  );
}
