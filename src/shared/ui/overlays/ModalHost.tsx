// Renders the open modal: backdrop click, Escape and the close (or cancel) button all close it. A
// confirmation is a narrow window with the two answers under the question. A content that fails to
// draw closes the modal with a notice.
import { useCallback } from 'react';
import { AnimatePresence } from 'motion/react';
import { useService, useStore } from '../../hooks/services.tsx';
import { useT } from '../../i18n/useT.ts';
import { ErrorBoundary } from '../ErrorBoundary.tsx';
import { ModalController } from './ModalController.tsx';
import { ModalFrame } from './ModalFrame.tsx';
import { ToastController } from './ToastController.ts';
import { useDialogTrap } from './useDialogTrap.ts';

export function ModalHost() {
  const controller = useService(ModalController);
  const toast = useService(ToastController);
  const { modal } = useStore(controller.store);
  const t = useT();
  const close = useCallback(() => controller.close(), [controller]);
  const box = useDialogTrap(modal, close);
  const fail = (error: unknown) => {
    close();
    toast.show(t('common.windowFailed'), 'error', String(error));
  };
  return (
    <div id="modal-root">
      <ErrorBoundary resetKey={modal} onError={fail}>
        <AnimatePresence>{modal ? <ModalFrame key="modal" modal={modal} box={box} onClose={close} /> : null}</AnimatePresence>
      </ErrorBoundary>
    </div>
  );
}
