// One part of the window around the view. A failing one gives way to its fallback, or to nothing,
// and leaves the rest working; the next navigation draws it again.
import type { ReactNode } from 'react';
import { useService, useStore } from '../shared/hooks/services.tsx';
import { Navigator } from '../shared/lib/Navigator.ts';
import { ErrorBoundary } from '../shared/ui/ErrorBoundary.tsx';

export function ShellPart({ fallback, children }: { fallback?: ReactNode; children: ReactNode }) {
  const route = useStore(useService(Navigator).store);
  return <ErrorBoundary resetKey={route} fallback={() => fallback}>{children}</ErrorBoundary>;
}
