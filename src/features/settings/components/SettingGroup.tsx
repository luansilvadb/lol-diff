// A titled block of the Application and Updates tabs: the title on the side, the content beside it.
import type { ReactNode } from 'react';

export function SettingGroup({ title, hint, children }: { title: string; hint?: string; children: ReactNode }) {
  return (
    <section className="set-group">
      <div className="set-group-head">
        <h2 className="set-h2">{title}</h2>
        {hint ? <span className="set-note">{hint}</span> : null}
      </div>
      {children}
    </section>
  );
}
