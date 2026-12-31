import type { Flow } from '../api';

/** Where income went, in the order of the chart and its sheets, with colours. */
export const flowParts = [
  { key: 'taxes', fill: 'chart-pay-mid' },
  { key: 'deductions', fill: 'chart-pay-pale' },
  { key: 'spent', fill: 'chart-spent' },
  { key: 'own', fill: 'chart-invested' },
  { key: 'left', fill: 'chart-cash' },
] as const;

/** Income less taxes, other deductions and spending. What was invested beyond it came from cash. */
export const available = (f: Flow) => f.own + f.left;
