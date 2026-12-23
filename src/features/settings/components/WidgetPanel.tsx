// The widget's settings: on or off, size, opacity, where it sits and its shortcut.
import { OPACITY_MIN } from '../../../core/settings/opacity.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { SCALE_MAX, SCALE_MIN } from '../../widget/index.ts';
import type { useWidgetSettings } from '../hooks/useWidgetSettings.ts';
import { RangeSetting } from './RangeSetting.tsx';
import { ShortcutRow } from './ShortcutRow.tsx';
import { SwitchRow } from './SwitchRow.tsx';

export function WidgetPanel({ widget: w }: { widget: ReturnType<typeof useWidgetSettings> }) {
  const t = useT();
  return (
    <section className="sup set-panel set-widget-panel" aria-label={t('overlay.title')}>
      <SwitchRow label={t('overlay.enabled')} on={w.enabled} onToggle={w.toggleEnabled} />
      <p className="set-note set-help">{t('overlay.borderless')}</p>
      <RangeSetting label={t('overlay.size')} min={SCALE_MIN * 100} max={SCALE_MAX * 100} step={5} value={w.size} onChange={w.setSize} onCommit={w.commitSize} />
      <RangeSetting label={t('overlay.opacity')} min={OPACITY_MIN * 100} max={100} value={w.opacity} onChange={w.setOpacity} onCommit={w.commitOpacity} />
      <div className="set-row">
        <div className="set-row-text">
          <strong>{t('overlay.position')}</strong>
          <span className="set-note">{t(w.moving ? 'overlay.positionMoving' : 'overlay.positionHint')}</span>
        </div>
        <button type="button" className="btn" aria-pressed={w.moving} onClick={() => { void w.toggleMoving(); }}>{t(w.moving ? 'overlay.moveDone' : 'overlay.move')}</button>
      </div>
      <ShortcutRow accelerator={w.toggleKey} failed={w.failed} onChange={w.setShortcut} />
    </section>
  );
}
