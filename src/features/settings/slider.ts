// The filled part of a slider's track. The centre of the 18px thumb travels from 10px to
// 100% - 10px (the track has a 1px border), so the fill follows it instead of the bare
// percentage.
export function sliderFill(value: number, min: number, max: number): string {
  const f = Math.min(1, Math.max(0, (value - min) / (max - min)));
  const x = `calc(${+(100 * f).toFixed(3)}% + ${+(10 - 20 * f).toFixed(3)}px)`;
  return `linear-gradient(90deg, var(--active) ${x}, transparent ${x})`;
}
