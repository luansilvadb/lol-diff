// The widget's global shortcut: shown as keys, changed by pressing the new combination.
import { useT } from '../../../shared/i18n/useT.ts';
import { useShortcutCapture } from '../hooks/useShortcutCapture.ts';
import { shortcutKeys } from '../shortcut.ts';

const HINTS = { press: 'overlay.shortcutPress', needsModifier: 'overlay.shortcutNeedsMod', unsupported: 'overlay.shortcutUnsupported' } as const;

export function ShortcutRow({ accelerator, failed, onChange }: { accelerator: string; failed: string[]; onChange: (accelerator: string) => void }) {
  const t = useT();
  const { listening, hint, button, toggle } = useShortcutCapture(onChange);
  const keys = (value: string) => shortcutKeys(value, t('overlay.keySpace'));
  return (
    <div className="set-row set-shortcut">
      <div className="set-row-text">
        <strong>{t('overlay.shortcut')}</strong>
        <span className="set-note">{t('overlay.shortcutHint')}</span>
      </div>
      <button ref={button} type="button" className="btn" onClick={toggle}>{t(listening ? 'overlay.shortcutCancel' : 'overlay.shortcutChange')}</button>
      <div className="set-keys" role="status">
        {hint ? <span className="set-capture">{t(HINTS[hint])}</span> : keys(accelerator).map((k, i) => <kbd key={`${k}-${i}`}>{k}</kbd>)}
        {!listening && failed.length ? <span className="set-failed">{t('overlay.shortcutFailed', { keys: failed.map((f) => keys(f).join('+')).join(', ') })}</span> : null}
      </div>
    </div>
  );
}
