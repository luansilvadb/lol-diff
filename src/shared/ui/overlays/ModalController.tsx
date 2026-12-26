// The one modal of the main window (champion picker, confirmations, player sheet).
import type { ReactNode } from 'react';
import { Store } from '../../lib/Store.ts';

export interface ModalSpec {
  title: string;
  body: ReactNode;
  actions?: ReactNode;
  // A little to read, not a screen of its own.
  small?: boolean;
  // A question to answer: the button that says yes, named after what it does.
  confirm?: { label: string; yes: () => void };
  // Runs once however the modal is closed (button, backdrop, Escape or code).
  onClose?: () => void;
}

export class ModalController {
  readonly store = new Store<{ modal: ModalSpec | null }>({ modal: null });
  // Grows with everything asked of the modal, so that an opening still waiting knows it is old.
  private asked = 0;

  // Returns a function closing this modal (a no-op once another one replaced it).
  open(spec: ModalSpec): () => void {
    this.close();
    this.store.set({ modal: spec });
    return () => { if (this.store.get().modal === spec) this.close(); };
  }

  close() {
    this.abandon();
    const { modal } = this.store.get();
    if (!modal) return;
    this.store.set({ modal: null });
    modal.onClose?.();
  }

  // Drops a window still waiting to open; the one on screen, if any, stays.
  abandon() {
    this.asked++;
  }

  // Opens once `ready` is done, unless something else was asked of the modal meanwhile: another
  // window, to abandon or to close (also with none open, as by leaving the screen it was asked
  // from).
  async openWhen(ready: Promise<unknown>, spec: () => ModalSpec): Promise<void> {
    const mine = ++this.asked;
    await ready;
    if (mine === this.asked) this.open(spec());
  }

  // Resolves true when confirmed, false otherwise.
  confirm(title: string, message: string, confirmLabel: string): Promise<boolean> {
    return new Promise((resolve) => {
      let ok = false;
      const yes = () => { ok = true; this.close(); };
      this.open({
        title,
        body: <p>{message}</p>,
        confirm: { label: confirmLabel, yes },
        onClose: () => resolve(ok),
      });
    });
  }
}
