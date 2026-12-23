// The main window: the champion art behind everything, title bar, update banner, sidebar with
// the current view, and the modal, tooltip and toast layers. The window is shown once the first
// frame is rendered.
import { useEffect } from 'react';
import { mainWindow } from '../platform/index.ts';
import { BackdropHost } from '../shared/ui/backdrop/BackdropHost.tsx';
import { MotionRoot } from '../shared/ui/motion/MotionRoot.tsx';
import { ModalHost } from '../shared/ui/overlays/ModalHost.tsx';
import { ToastHost } from '../shared/ui/overlays/ToastHost.tsx';
import { TooltipHost } from '../shared/ui/overlays/TooltipHost.tsx';
import { UpdateBanner } from '../features/appUpdate/index.ts';
import { ShellPart } from './ShellPart.tsx';
import { Sidebar } from './Sidebar.tsx';
import { SidebarFallback } from './SidebarFallback.tsx';
import { Titlebar } from './Titlebar.tsx';
import { TitlebarFallback } from './TitlebarFallback.tsx';
import { useAutoNavigation } from './useAutoNavigation.ts';
import { ViewSwitch } from './ViewSwitch.tsx';

export function App({ version }: { version: string }) {
  useAutoNavigation();
  useEffect(() => { void mainWindow.show(); }, []);
  return (
    <MotionRoot>
      <ShellPart><BackdropHost /></ShellPart>
      <ShellPart fallback={<TitlebarFallback />}><Titlebar /></ShellPart>
      <ShellPart><UpdateBanner /></ShellPart>
      <div className="shell">
        <ShellPart fallback={<SidebarFallback />}><Sidebar /></ShellPart>
        <ViewSwitch version={version} />
      </div>
      <ModalHost />
      <TooltipHost />
      <ToastHost />
    </MotionRoot>
  );
}
