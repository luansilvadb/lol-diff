// Renders the open modal: backdrop click, Escape and the close (or cancel) button all close it. A
// confirmation is a narrow window with the two answers under the question. A content that fails to
// draw closes the modal with a notice.
import { useCallback, useId } from 'react';
import { useService, useStore } from '../../hooks/services.tsx';
import { useT } from '../../i18n/useT.ts';
import { ErrorBoundary } from '../ErrorBoundary.tsx';
import { ModalController } from './ModalController.tsx';
import { ToastController } from './ToastController.ts';
import { useDialogTrap } from './useDialogTrap.ts';

export function ModalHost() {
  const controller = useService(ModalController);
  const toast = useService(ToastController);
  const { modal } = useStore(controller.store);
  const t = useT();
  const id = useId();
  const close = useCallback(() => controller.close(), [controller]);
  const box = useDialogTrap(modal, close);
  if (!modal) return <div id="modal-root" />;
  const { confirm } = modal;
  const fail = (error: unknown) => {
    close();
    toast.show(t('common.windowFailed'), 'error', String(error));
  };
  return (
    <div id="modal-root">
      <ErrorBoundary resetKey={modal} onError={fail}>
        <div className="modal-backdrop" onClick={(e) => { if (e.target === e.currentTarget) close(); }}>
          <div ref={box} className={confirm ? 'modal confirm' : 'modal'} role={confirm ? 'alertdialog' : 'dialog'} aria-modal="true"
            aria-labelledby={`${id}-title`} aria-describedby={confirm ? `${id}-body` : undefined} tabIndex={-1}>
            <div className="modal-head">
              <h2 id={`${id}-title`}>{modal.title}</h2>
              {confirm ? null : (
                <>
                  <div className="spacer" />
                  {modal.actions}
                  <button type="button" className="btn small ghost" onClick={close}>{t('common.close')}</button>
                </>
              )}
            </div>
            <div className="modal-body" id={`${id}-body`}>{modal.body}</div>
            {confirm ? (
              <div className="modal-foot">
                {/* The harmless answer has the focus, so Enter by habit destroys nothing. */}
                <button type="button" className="btn ghost" data-autofocus onClick={close}>{t('common.cancel')}</button>
                <button type="button" className="btn primary" onClick={confirm.yes}>{confirm.label}</button>
              </div>
            ) : null}
          </div>
        </div>
      </ErrorBoundary>
    </div>
  );
}
