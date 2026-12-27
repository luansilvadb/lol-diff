// The current view inside the scrolling main area.
import { useEffect, useMemo, useRef, type ReactNode } from 'react';
import { isStage } from '../core/navigation/stages.ts';
import { useService, useStore } from '../shared/hooks/services.tsx';
import { Navigator, needsPreparation, type Route, type ViewName } from '../shared/lib/Navigator.ts';
import { ErrorBoundary } from '../shared/ui/ErrorBoundary.tsx';
import { TooltipController } from '../shared/ui/overlays/TooltipController.ts';
import { BuildView } from '../features/builds/index.ts';
import { DraftView } from '../features/champSelect/index.ts';
import { ClientService } from '../features/client/index.ts';
import { ChampionsView, ChampionView, ItemsView, PreparationView, useMaybeGameData, useReturnTrail } from '../features/database/index.ts';
import { ForceView } from '../features/force/index.ts';
import { LiveView, LoadingView } from '../features/liveGame/index.ts';
import { HistoryView, PostGameView } from '../features/matchHistory/index.ts';
import { SettingsView } from '../features/settings/index.ts';
import { ScreenError } from './ScreenError.tsx';

interface Shown { params: Route['params']; unsupported: boolean; version: string }

const SCREENS: Record<ViewName, (shown: Shown) => ReactNode> = {
  draft: ({ unsupported }) => <DraftView unsupported={unsupported} />,
  loading: ({ unsupported }) => <LoadingView unsupported={unsupported} />,
  live: ({ unsupported }) => <LiveView unsupported={unsupported} />,
  postgame: () => <PostGameView />,
  history: () => <HistoryView />,
  build: () => <BuildView />,
  champions: () => <ChampionsView />,
  champion: ({ params }) => <ChampionView id={params.id} />,
  items: () => <ItemsView />,
  force: () => <ForceView />,
  settings: ({ version }) => <SettingsView version={version} />,
};

export function ViewSwitch({ version }: { version: string }) {
  const route = useStore(useService(Navigator).store);
  const tooltip = useService(TooltipController);
  const client = useStore(useService(ClientService).store);
  const data = useMaybeGameData();
  const ref = useRef<HTMLElement>(null);
  // The champion page and the build route need to know the screens behind them.
  useReturnTrail();
  const preparing = needsPreparation(route.name, !!data);
  // Another database gets a failed screen another try, like another route.
  const attempt = useMemo(() => [route, data], [route, data]);
  const unsupported = !!client.mode && !client.mode.supported && client.phase !== 'None';
  useEffect(() => {
    tooltip.hide();
    if (ref.current) ref.current.scrollTop = 0;
  }, [route, tooltip]);
  return (
    <main id="view" className="view" ref={ref}>
      {/* A failing screen leaves the shell working; navigating (a new route) clears the error. */}
      <ErrorBoundary resetKey={attempt} fallback={(error, retry) => <ScreenError error={error} retry={retry} stage={!preparing && isStage(route.name)} />}>
        {preparing ? <PreparationView /> : SCREENS[route.name]({ params: route.params, unsupported, version })}
      </ErrorBoundary>
    </main>
  );
}
