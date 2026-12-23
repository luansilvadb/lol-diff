// The champion of the details window: damage type, the player's record with it, what it does,
// and the ways to its build and its page.
import { championBrief } from '../../../core/engine/team/briefs.ts';
import { useService } from '../../../shared/hooks/services.tsx';
import { useT } from '../../../shared/i18n/useT.ts';
import { Navigator } from '../../../shared/lib/Navigator.ts';
import { ModalController } from '../../../shared/ui/overlays/ModalController.tsx';
import { useGameData } from '../../database/index.ts';
import { RecordChip } from '../../matchHistory/index.ts';
import { BriefLine } from './BriefLine.tsx';

interface Props { championId: string; enemyId: string | null; onBuild: () => void }

export function DetailsHead({ championId, enemyId, onBuild }: Props) {
  const t = useT();
  const data = useGameData();
  const nav = useService(Navigator);
  const modal = useService(ModalController);
  const c = data.champ(championId);
  if (!c) return null;
  return (
    <div className="draft-details-head">
      <div className="draft-details-actions">
        <span className={`chip ${c.damageType === 'AP' ? 'ap' : 'ad'}`}>{c.damageType}</span>
        <RecordChip championId={championId} enemyId={enemyId} />
        <span className="spacer" />
        <button type="button" className="btn small" onClick={onBuild}>{t('draft.showBuild')}</button>
        <button type="button" className="btn small" onClick={() => { modal.close(); nav.navigate('champion', { id: championId }); }}>
          {t('draft.championPage')}
        </button>
      </div>
      <BriefLine brief={championBrief(data.db.byId[championId])} />
    </div>
  );
}
