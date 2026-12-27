// Entry of the main window.
import { createRoot } from 'react-dom/client';
import '@fontsource-variable/commissioner/full.css';
import '../styles/tokens.css';
import '../styles/base.css';
import '../styles/shell.css';
import '../styles/backdrop.css';
import '../styles/controls.css';
import '../styles/choices.css';
import '../styles/motion.css';
import '../styles/components.css';
import '../styles/rank-badge.css';
import '../styles/tuning.css';
import '../styles/popups.css';
import '../styles/why.css';
import '../styles/item-desc.css';
import '../styles/charts.css';
import '../styles/draft.css';
import '../styles/draft-focus.css';
import '../styles/draft-picker.css';
import '../styles/draft-notes.css';
import '../styles/loading.css';
import '../styles/live.css';
import '../styles/live-pick.css';
import '../styles/live-now.css';
import '../styles/live-build.css';
import '../styles/live-enemies.css';
import '../styles/live-teams.css';
import '../styles/live-charts.css';
import '../styles/live-runes.css';
import '../styles/postgame.css';
import '../styles/postgame-team.css';
import '../styles/history.css';
import '../styles/history-tabs.css';
import '../styles/player-sheet.css';
import '../styles/player-sheet-lists.css';
import '../styles/library.css';
import '../styles/library-items.css';
import '../styles/force.css';
import '../styles/champion.css';
import '../styles/champion-cards.css';
import '../styles/loadout.css';
import '../styles/settings.css';
import '../styles/settings-game.css';
import '../styles/settings-widget.css';
import '../styles/settings-app.css';
import '../styles/progress.css';
import '../styles/progress-side.css';
import '../styles/update-banner.css';
import { mainWindow } from '../platform/index.ts';
import { ServicesProvider } from '../shared/hooks/services.tsx';
import { Translator } from '../shared/i18n/Translator.ts';
import { App } from './App.tsx';
import { startApp } from './startApp.ts';

const root = document.getElementById('root');
if (root) {
  startApp().then(({ registry, version }) => {
    createRoot(root).render(<ServicesProvider registry={registry}><App version={version} /></ServicesProvider>);
  }).catch((e: unknown) => {
    // Show the window anyway, so a failed start is visible instead of an invisible process. The
    // services may be missing; the page knows the language (the default until settings load).
    const { t } = new Translator(document.documentElement.lang);
    console.error('[start]', e);
    const notice = document.createElement('p');
    notice.className = 'start-failed';
    notice.setAttribute('role', 'alert');
    notice.textContent = t('app.startFailed');
    // The technical message, for whoever reports the failure.
    notice.title = e instanceof Error ? e.message : String(e);
    root.replaceChildren(notice);
    void mainWindow.show();
  });
}
