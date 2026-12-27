// The mark next to the patch while new data cannot be fetched, with what that means on hover and
// for screen readers.
import { useEffect } from 'react';
import { DatabaseService } from '../features/database/index.ts';
import { useService, useStore } from '../shared/hooks/services.tsx';
import { useT } from '../shared/i18n/useT.ts';
import { fmtPatch } from '../shared/lib/format.ts';
import { TooltipController } from '../shared/ui/overlays/TooltipController.ts';
import { useTooltip } from '../shared/ui/overlays/useTooltip.ts';

export function FetchFailingMark() {
  const t = useT();
  const { data, situation } = useStore(useService(DatabaseService).store);
  const controller = useService(TooltipController);
  // Without data there is no patch to stand next to: the preparation screen says what is going on.
  const reason = data?.meta && situation?.fetchFailing ? t('status.fetchFailingWhy', { patch: fmtPatch(data.meta.version) }) : '';
  const tooltip = useTooltip(reason ? () => <p>{reason}</p> : null);
  // A mark that goes away under the cursor never hears the cursor leave.
  useEffect(() => () => controller.hide(), [controller, reason]);
  if (!reason) return null;
  return (
    <span className="title-status title-fetch-failing" id="fetch-failing" {...tooltip}>
      {t('status.fetchFailing')}
      <span className="sr-only">: {reason}</span>
    </span>
  );
}
