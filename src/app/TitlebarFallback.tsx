// The title bar when drawing the real one failed: the window can still be dragged, minimized and
// closed. It uses neither the app's services nor the shared bar, either of which may be what failed.
import { windowFrame } from '../platform/index.ts';
import { Translator } from '../shared/i18n/Translator.ts';

const BUTTONS = [
  { key: 'window.minimize', className: 'titlebar-button', path: 'M0 5.5h10', press: () => windowFrame.minimize() },
  { key: 'window.close', className: 'titlebar-button close', path: 'M0 0l10 10M10 0L0 10', press: () => windowFrame.close() },
];

export function TitlebarFallback() {
  // The page carries the language in use (I18nService).
  const { t } = new Translator(document.documentElement.lang);
  return (
    <header className="titlebar" data-tauri-drag-region="deep">
      <div className="titlebar-brand"><span className="titlebar-name">{t('app.name')}</span></div>
      <div className="titlebar-extra" />
      <div className="titlebar-controls">
        {BUTTONS.map((b) => (
          <button key={b.key} type="button" className={b.className} title={t(b.key)} aria-label={t(b.key)} onClick={() => void b.press()}>
            <svg width="10" height="10" viewBox="0 0 10 10" fill="none" stroke="currentColor" aria-hidden="true"><path d={b.path} /></svg>
          </button>
        ))}
      </div>
    </header>
  );
}
