// The navigation sidebar: Now, History, Library and, at the bottom, Settings. "Now" leads to
// the step of the match going on and carries a dot when that happens while the player is
// elsewhere.
import { activity, nowStage } from '../core/navigation/stages.ts';
import { useMaybeGameData } from '../features/database/index.ts';
import { useService, useStore } from '../shared/hooks/services.tsx';
import { useT } from '../shared/i18n/useT.ts';
import { Navigator, sectionOf, shownView, type SectionName } from '../shared/lib/Navigator.ts';
import { NavEntry } from './NavEntry.tsx';
import { useMatchSignals } from './useMatchSignals.ts';

export function Sidebar() {
  const t = useT();
  const nav = useService(Navigator);
  const { name } = useStore(nav.store);
  const signals = useMatchSignals();
  const active = sectionOf(shownView(name, !!useMaybeGameData()));
  const pending = active === 'now' ? null : activity(signals);
  const entry = (section: SectionName, open: () => void) => (
    <NavEntry section={section} active={active === section} pending={section === 'now' ? pending : null} onOpen={open} />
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
