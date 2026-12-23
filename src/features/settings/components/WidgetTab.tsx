// "Widget": its settings beside a sample that follows them.
import { useEndPreviewOnLeave } from '../hooks/useEndPreviewOnLeave.ts';
import { useWidgetSettings } from '../hooks/useWidgetSettings.ts';
import { WidgetPanel } from './WidgetPanel.tsx';
import { WidgetScene } from './WidgetScene.tsx';

export function WidgetTab() {
  const widget = useWidgetSettings();
  useEndPreviewOnLeave();
  return (
    <div className="set-widget">
      <WidgetPanel widget={widget} />
      <WidgetScene enabled={widget.enabled} scale={widget.size / 100} opacity={widget.opacity / 100} />
    </div>
  );
}
