// Large windows are drawn enlarged (CSS zoom, styles/shell.css). Mouse events and the window's
// size then come in window pixels while positions and sizes inside the page are CSS pixels of
// the enlarged content; this is the factor between them.
export const zoomOf = (el: Element): number => el.currentCSSZoom || 1;
