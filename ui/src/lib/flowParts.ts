/** Where income went, in the order of the chart and its sheets, with colours. */
export const flowParts = [
  { key: 'taxes', fill: 'chart-pay-mid' },
  { key: 'deductions', fill: 'chart-pay-pale' },
  { key: 'spent', fill: 'chart-spent' },
  { key: 'own', fill: 'chart-invested' },
  { key: 'left', fill: 'chart-cash' },
] as const;
