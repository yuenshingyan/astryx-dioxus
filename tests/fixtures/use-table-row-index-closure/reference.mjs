// Offline source replay of Meta Astryx 476a3153417dbf75c565f7df05b0784e94ddd59e.
// Rows, headers and widths: packages/cli/assets/templates/blocks/components/Table/TableRowIndexTable.tsx.
// Ordinal typography/width: packages/core/src/Table/plugins/rowIndex/useTableRowIndex.tsx.
// Default frame: Table.tsx, BaseTable.tsx, columnUtils.ts, TableCell.tsx and TableHeaderCell.tsx.
// Values resolved from core/src/theme/tokens.stylex.ts and themes/neutral/src/
// {neutralTheme.ts,neutralPaletteRefs.generated.ts} at a 16px root.
export const neutral = {
  light: {surface: '#ffffff', primary: '#000000', secondary: '#474747', border: '#00000014'},
  dark: {surface: '#262626', primary: '#ffffff', secondary: '#9e9e9e', border: '#ffffff1a'},
};

const tracks = [
  ['Nightfall', 'Ava Chen', 1820],
  ['Ember', 'Liam Park', 942],
  ['Tidal', 'Zoe Vega', 3310],
  ['Cinder', 'Max Ross', 604],
  ['Halcyon', 'Mia Cole', 2075],
];

export function referenceTable({primary, secondary, border}) {
  const frame = 'border-collapse:collapse;border-spacing:0;table-layout:fixed;width:100%;min-width:378px';
  const cell = 'box-sizing:border-box;padding:8px 12px;font-size:14px;overflow:hidden;max-width:0';
  const header = `${cell};color:${secondary};font-weight:600;white-space:nowrap;text-overflow:ellipsis`;
  const rule = `border-bottom:1px solid ${border}`;
  const widths = ['width:48px;min-width:48px', 'width:50%;min-width:120px',
    'width:50%;min-width:120px', 'width:90px;min-width:90px'];
  const alignment = index => index === 0 || index === 3 ? 'end' : 'start';
  const head = ['#', 'Title', 'Artist', 'Plays'].map((name, i) =>
    `<th scope="col" style="${header};${rule};${widths[i]};text-align:${alignment(i)}">${name}</th>`,
  ).join('');
  const number = `font-family:'SF Mono',Monaco,Consolas,monospace;font-size:12px;` +
    `font-variant-numeric:tabular-nums;color:${secondary}`;
  const body = `${cell};vertical-align:middle;overflow-wrap:break-word;word-break:break-word`;
  const rows = tracks.map((track, index) => {
    const content = [`<span style="${number}">${index + 1}</span>`, ...track];
    const divider = index === tracks.length - 1 ? '' : `;${rule}`;
    return `<tr>${content.map((value, i) =>
      `<td style="${body}${divider};text-align:${alignment(i)}">${value}</td>`,
    ).join('')}</tr>`;
  }).join('');
  return `<table style="${frame};color:${primary};font-family:inherit">` +
    `<thead><tr>${head}</tr></thead><tbody>${rows}</tbody></table>`;
}
