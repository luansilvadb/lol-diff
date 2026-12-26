// The window of an open modal: it grows into place over a backdrop that dims the screen, and
// leaves quicker. While it leaves nothing in it can be pressed or reached, and it keeps what it
// was showing.
import { useId, type RefObject } from 'react';
import { useIsPresent } from 'motion/react';
import * as m from 'motion/react-m';
import { useT } from '../../i18n/useT.ts';
import { cx } from '../../lib/format.ts';
import { LEAVE, OPEN } from '../motion/transitions.ts';
import { CloseButton } from '../CloseButton.tsx';
import type { ModalSpec } from './ModalController.tsx';

interface Props { modal: ModalSpec; box: RefObject<HTMLDivElement | null>; onClose: () => void }

const AWAY = { opacity: 0, scale: 0.97, y: 14 };

export function ModalFrame({ modal, box, onClose }: Props) {
  const t = useT();
  const id = useId();
  const open = useIsPresent();
  const { confirm } = modal;
  return (
    <m.div className="modal-backdrop" inert={!open} onClick={(e) => { if (e.target === e.currentTarget) onClose(); }}
      initial={{ opacity: 0 }} animate={{ opacity: 1 }} exit={{ opacity: 0, transition: LEAVE }} transition={{ duration: 0.18 }}>
      <m.div ref={box} className={cx('modal', confirm && 'confirm', modal.small && 'small')} role={confirm ? 'alertdialog' : 'dialog'} aria-modal="true"
        aria-labelledby={`${id}-title`} aria-describedby={confirm ? `${id}-body` : undefined} tabIndex={-1}
        initial={AWAY} animate={{ opacity: 1, scale: 1, y: 0 }} exit={{ ...AWAY, transition: LEAVE }} transition={OPEN}>
        <div className="modal-head">
          <h2 id={`${id}-title`}>{modal.title}</h2>
          {confirm ? null : (
            <>
              <div className="spacer" />
              {modal.actions}
              <CloseButton onClick={onClose} />
            </>
          )}
        </div>
        <div className="modal-body" id={`${id}-body`}>{modal.body}</div>
        {confirm ? (
          <div className="modal-foot">
            {/* The harmless answer has the focus, so Enter by habit destroys nothing. */}
            <button type="button" className="btn ghost" data-autofocus onClick={onClose}>{t('common.cancel')}</button>
            <button type="button" className="btn primary" onClick={confirm.yes}>{confirm.label}</button>
          </div>
        ) : null}
      </m.div>
    </m.div>
  );
}
