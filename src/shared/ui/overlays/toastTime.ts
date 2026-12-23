// How long a notice stays: long enough to be read, errors longer since something has to be done.
export type ToastKind = 'success' | 'error' | 'info';

export function toastTime(message: string, kind: ToastKind): number {
  // About 14 characters a second, after a moment to notice the notice.
  const reading = 1500 + message.length * 70;
  const [least, most] = kind === 'error' ? [6000, 12000] : [3500, 8000];
  return Math.min(most, Math.max(least, reading));
}
