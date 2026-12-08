// Design-system defaults for Observable Plot charts (docs/design/README.md,
// "Charts"): flat fills, 1px rule gridlines, mono 11px axis labels, words in
// the legend, recorded series in ink or ice, projected in dashed pencil.
import type * as Plot from '@observablehq/plot';

/** A design token's value, e.g. token('ice') -> "#1d5560". */
export function token(name: string): string {
  return getComputedStyle(document.documentElement).getPropertyValue(`--${name}`).trim();
}

export function base(): Partial<Plot.PlotOptions> {
  return {
    style: {
      background: 'transparent',
      color: token('ink-3'),
      fontFamily: token('font-mono'),
      fontSize: '11px',
      overflow: 'visible',
    },
    marginLeft: 44,
    marginRight: 8,
    marginTop: 12,
    marginBottom: 24,
  };
}

/** Horizontal gridlines in the rule colour, behind the marks. */
export function grid(ticks?: number | number[]) {
  return { grid: true, ticks, tickSize: 0 } as const;
}

