// Offline replay of Meta Astryx 476a3153417dbf75c565f7df05b0784e94ddd59e.
// Row paint: packages/core/src/Table/TableRow.tsx (children mode, no plugins).
// Geometry and dividers: BaseTable.tsx, TableCell.tsx and TableHeaderCell.tsx.
// Neutral tokens: packages/themes/neutral/src/{neutralTheme.ts,neutralPaletteRefs.generated.ts};
// compact spacing and type roles: packages/core/src/theme/tokens.stylex.ts, at a 16px root.
export const neutral = {
  light: {surface: '#ffffff', ink: '#000000', secondary: '#474747', border: '#00000014', stripe: '#f1f1f1', hover: '#0000000d'},
  dark: {surface: '#262626', ink: '#ffffff', secondary: '#9e9e9e', border: '#ffffff1a', stripe: '#1b1b1b', hover: '#ffffff0d'},
};

// The copy comes from the port's test inputs, not a named upstream TableRow example.
export function referenceTable(settings, colors) {
  if (settings === null) {
    return '<table style="border-spacing:0;text-align:start"><tbody><tr>' +
      '<th scope="row">Documentation</th><td>8</td></tr></tbody></table>';
  }
  const {dividers, isStriped, hasHover} = settings;
  const rowDividers = dividers === 'rows' || dividers === 'grid';
  const columnDividers = dividers === 'columns' || dividers === 'grid';
  const rule = `1px solid ${colors.border}`;
  const cell = 'padding:4px 8px;box-sizing:border-box;font-size:14px;max-width:0;overflow:hidden';
  const heading = `${cell};font-weight:600;color:${colors.secondary};text-align:start;` +
    `white-space:nowrap;text-overflow:ellipsis;border-bottom:${rule}`;
  const body = [['Revenue', '$1.2M'], ['Users', '12,400'], ['Retention', '82%']].map(([label, value], index, rows) => {
    const style = `${cell};vertical-align:middle;overflow-wrap:break-word;word-break:break-word` +
      (rowDividers && index < rows.length - 1 ? `;border-bottom:${rule}` : '');
    const columnRule = columnDividers ? `;border-inline-end:${rule}` : '';
    return `<tr class="row-reference-body${isStriped && index % 2 === 1 ? ' row-reference-stripe' : ''}">` +
      `<td style="${style}${columnRule}">${label}</td><td style="${style};text-align:end">${value}</td></tr>`;
  }).join('');
  // Resolve the steady-state paint independently of the port's transition.
  // The even row's background is replaced, not layered under the hover tint.
  return `<style>
    .row-reference-stripe { background-color: ${colors.stripe}; }
    @media (hover: hover) {
      ${hasHover ? `.row-reference-body:hover { background-color: ${colors.hover}; }` : ''}
    }
  </style><table style="width:100%;border-collapse:collapse;border-spacing:0;table-layout:auto;font-family:inherit;color:${colors.ink}">
    <thead><tr><th scope="col" style="${heading}${columnDividers ? `;border-inline-end:${rule}` : ''}">Metric</th>
      <th scope="col" style="${heading}">Q1</th></tr></thead>
    <tbody>${body}</tbody><tfoot><tr><th scope="row">Total</th><td>12</td></tr></tfoot>
  </table>`;
}
