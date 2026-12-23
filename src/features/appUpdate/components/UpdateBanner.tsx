// The strip under the title bar once an update is downloaded; the download itself stays quiet
// (Settings shows its progress). It makes its room by sliding the screen down.
import { AnimatePresence } from 'motion/react';
import * as m from 'motion/react-m';
import { useService, useStore } from '../../../shared/hooks/services.tsx';
import { useT } from '../../../shared/i18n/useT.ts';
import { OPEN } from '../../../shared/ui/motion/transitions.ts';
import { AppUpdateService } from '../AppUpdateService.ts';
import { UpdateActions } from './UpdateActions.tsx';
import { updateStatus } from './updateStatus.ts';

export function UpdateBanner() {
  const t = useT();
  const update = useStore(useService(AppUpdateService).store);
  const status = updateStatus(update);
  return (
    <AnimatePresence>
      {update.state === 'downloaded' ? (
        <m.div key="banner" className="update-room" initial={{ height: 0, opacity: 0 }} animate={{ height: 'auto', opacity: 1 }} exit={{ height: 0, opacity: 0 }} transition={OPEN}>
          <div id="update-banner" className="sup update-banner" role="status">
            <span className="update-banner-dot" aria-hidden="true" />
            <span className="update-banner-text">{t(status.key, status.params)}</span>
            <UpdateActions small />
          </div>
        </m.div>
      ) : null}
    </AnimatePresence>
  );
}
