// The navigation sidebar: Now, History, Library and, at the bottom, Settings. "Now" leads to
// the step of the match going on and carries a dot when that happens while the player is
// elsewhere.
import { activity, nowStage } from '../core/navigation/stages.ts';
import { useMaybeGameData } from '../features/database/index.ts';
import { useService, useStore } from '../shared/hooks/services.tsx';
import { useT } from '../shared/i18n/useT.ts';
import { Navigator, sectionOf, shownView, type SectionName } from '../shared/lib/Navigator.ts';
import { NavIcon } from '../shared/ui/icons.tsx';
import { useMatchSignals } from './useMatchSignals.ts';

export function Sidebar() {
  const t = useT();
  const nav = useService(Navigator);
  const { name } = useStore(nav.store);
  const signals = useMatchSignals();
  const active = sectionOf(shownView(name, !!useMaybeGameData()));
  const pending = active === 'now' ? null : activity(signals);
  const entry = (section: SectionName, open: () => void) => (
    <button type="button" className="nav-btn" data-section={section} aria-current={active === section ? 'page' : undefined} onClick={open}>
      <NavIcon name={section} />
      <span>{t(`nav.${section}`)}</span>
      {section === 'now' && pending ? (
        <>
          <span className="nav-dot" aria-hidden="true" />
          <span className="sr-only">{t(pending === 'draft' ? 'nav.pendingDraft' : 'nav.pendingMatch')}</span>
        </>
      ) : null}
      {active === section ? <span className="hz" aria-hidden="true" /> : null}
    </button>
  );
  return (
    <nav className="sidebar" id="nav" aria-label={t('nav.main')}>
      {entry('now', () => nav.navigate(nowStage(signals, nav.lastStage)))}
      {entry('history', () => nav.navigate('history'))}
      {entry('library', () => nav.navigate(nav.lastLibrary))}
      <div className="spacer" />
      {entry('settings', () => nav.navigate('settings'))}
    </nav>
  );
}
