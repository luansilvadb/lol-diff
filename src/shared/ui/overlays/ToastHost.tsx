// The notice on screen. Both live regions are always in the page, so what appears in them is
// announced: an error at once (alert), the rest in its turn (status).
import { useService, useStore } from '../../hooks/services.tsx';
import { ToastController } from './ToastController.ts';
import type { ToastKind } from './toastTime.ts';

// A shape per kind, so it is not told by colour alone.
const SYMBOLS: Record<ToastKind, string> = {
  success: 'M5 12.5l4.5 4.5L19 7.5',
  error: 'M12 4l9 16H3zM12 10v4M12 17v.5',
  info: 'M12 3a9 9 0 1 0 0 18a9 9 0 0 0 0-18zM12 11v6M12 7.5v.5',
};

export function ToastHost() {
  const { message, kind, detail, visible } = useStore(useService(ToastController).store);
  const notice = visible ? (
    <div className={`toast ${kind}`} title={detail || undefined}>
      <svg viewBox="0 0 24 24" aria-hidden="true"><path d={SYMBOLS[kind]} /></svg>
      <span>{message}</span>
    </div>
  ) : null;
  return (
    <div id="toast">
      <div role="status">{kind === 'error' ? null : notice}</div>
      <div role="alert">{kind === 'error' ? notice : null}</div>
    </div>
  );
}
