// The mark next to the patch when the data on screen is known not to be the newest, with the
// reason on hover and for screen readers.
import { useEffect } from 'react';
import { DatabaseService } from '../features/database/index.ts';
import { useService, useStore } from '../shared/hooks/services.tsx';
import { useT } from '../shared/i18n/useT.ts';
import { TooltipController } from '../shared/ui/overlays/TooltipController.ts';
import { useTooltip } from '../shared/ui/overlays/useTooltip.ts';
import { outdatedReason } from './titleStatus.ts';

export function OutdatedMark() {
  const t = useT();
  const { data, situation } = useStore(useService(DatabaseService).store);
  const controller = useService(TooltipController);
  // Without data there is no patch to mark: the preparation screen says what is going on.
  const reason = data && situation?.outdated ? outdatedReason(situation.outdated, t) : '';
  const tooltip = useTooltip(reason ? () => <p>{reason}</p> : null);
  // A mark that goes away under the cursor never hears the cursor leave.
  useEffect(() => () => controller.hide(), [controller, reason]);
  if (!reason) return null;
  return (
    <span className="title-status title-outdated" id="outdated" {...tooltip}>
      {t('status.outdated')}
      <span className="sr-only">: {reason}</span>
    </span>
  );
}
