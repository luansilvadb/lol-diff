// What the moving components of a window need around them: Motion's features (loaded once, without
// dragging, which the app does not use), the player's reduced motion preference and the enlarged
// page of large windows, whose positions Motion reads in window pixels.
import type { ReactNode } from 'react';
import { domLayout, LazyMotion, MotionConfig } from 'motion/react';
import { zoomOf } from '../../lib/zoom.ts';

const toPage = ({ x, y }: { x: number; y: number }) => {
  const zoom = zoomOf(document.body);
  return { x: x / zoom, y: y / zoom };
};

export function MotionRoot({ children }: { children: ReactNode }) {
  return (
    <LazyMotion features={domLayout} strict>
      <MotionConfig reducedMotion="user" transformPagePoint={toPage}>{children}</MotionConfig>
    </LazyMotion>
  );
}
