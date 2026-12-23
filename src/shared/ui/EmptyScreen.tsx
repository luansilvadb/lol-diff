// A screen with nothing but a note: whatever heads it (the stage bar), then the note centred in the
// room left under it. One place for that geometry, so the note does not move from a step of a
// match to the next.
import type { ReactNode } from 'react';

export function EmptyScreen({ bar, children }: { bar?: ReactNode; children: ReactNode }) {
  return (
    <div className="empty-screen">
      {bar}
      <div className="empty-fill">{children}</div>
    </div>
  );
}
