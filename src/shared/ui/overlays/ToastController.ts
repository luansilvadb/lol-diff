// Short notices at the bottom of the main window: export results and errors.
import { Store } from '../../lib/Store.ts';
import { toastTime, type ToastKind } from './toastTime.ts';

// The detail is a technical message, shown only on hover.
export interface ToastState { message: string; kind: ToastKind; detail: string; visible: boolean }

export class ToastController {
  readonly store = new Store<ToastState>({ message: '', kind: 'info', detail: '', visible: false });
  private timer: ReturnType<typeof setTimeout> | undefined;

  show(message: string, kind: ToastKind = 'success', detail = '') {
    this.store.set({ message, kind, detail, visible: true });
    clearTimeout(this.timer);
    this.timer = setTimeout(() => this.store.set({ visible: false }), toastTime(message, kind));
  }
}
