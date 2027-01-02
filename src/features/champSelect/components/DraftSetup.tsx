// The champion's starting items, runes and spells, compared with what is set in the client
// (details window).
import type { Build } from '../../../core/recommendation/generatedTypes.ts';
import { useService, useStore } from '../../../shared/hooks/services.tsx';
import { useT } from '../../../shared/i18n/useT.ts';
import { LoadoutPanels } from '../../builds/index.ts';
import { ClientService } from '../../client/index.ts';
import { ItemIcon } from '../../database/index.ts';
import type { DraftModel, Member } from '../types.ts';

export function DraftSetup({ build, model, me }: { build: Build | null; model: DraftModel; me: Member | undefined }) {
  const t = useT();
  const { draft } = useStore(useService(ClientService).store);
  const current = model.live && draft && me ? { runes: draft.myRunes, spells: me.spells || null } : null;
  return (
    <section className="draft-setup">
      <h3 className="sub">{t('draft.setup')}</h3>
      {build ? (
        <>
          <div className="draft-starters">
            <span className="muted">{t('build.start')}</span>
            <div className="build-strip">{build.starters.map((s) => <ItemIcon key={s.id} id={s.id} size="sm" count={s.count} />)}</div>
          </div>
          <LoadoutPanels build={build} current={current} parts={['runes', 'spells']} />
        </>
      ) : <p className="muted">{t('build.failed')}</p>}
    </section>
  );
}
