// The sidebar when drawing the real one failed: the four sections by name, with no icons, marks or
// match signals, any of which may be what failed.
import { useService } from '../shared/hooks/services.tsx';
import { Translator } from '../shared/i18n/Translator.ts';
import { Navigator } from '../shared/lib/Navigator.ts';

export function SidebarFallback() {
  const { t } = new Translator(document.documentElement.lang);
  const nav = useService(Navigator);
  const entry = (label: string, open: () => void) => <button type="button" className="nav-btn" onClick={open}>{t(label)}</button>;
  return (
    <nav className="sidebar" id="nav" aria-label={t('nav.main')}>
      {entry('nav.now', () => nav.navigate(nav.lastStage))}
      {entry('nav.history', () => nav.navigate('history'))}
      {entry('nav.library', () => nav.navigate(nav.lastLibrary))}
      <div className="spacer" />
      {entry('nav.settings', () => nav.navigate('settings'))}
    </nav>
  );
}
