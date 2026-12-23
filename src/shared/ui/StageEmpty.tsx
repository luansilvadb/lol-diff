// A screen with nothing to show yet: what is missing, when it appears and what can be done.
import { useRef, type ReactNode } from 'react';
import { useEntrance } from '../hooks/useEntrance.ts';

export function StageEmpty({ title, hint, children }: { title: string; hint?: string; children?: ReactNode }) {
  const note = useRef<HTMLDivElement>(null);
  useEntrance(note, title);
  return (
    <div ref={note} className="panel empty-state">
      <h2>{title}</h2>
      {hint ? <p className="muted">{hint}</p> : null}
      {children}
    </div>
  );
}
