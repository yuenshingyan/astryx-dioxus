// Static replay of Meta Astryx 476a3153417dbf75c565f7df05b0784e94ddd59e.
// Header declarations: packages/core/src/Table/{TableHeaderCell.tsx,table.stylex.ts}.
// Table geometry: packages/core/src/Table/BaseTable.tsx (children mode).
// Resolve tokens independently of the port at a 16px root using
// packages/core/src/theme/tokens.stylex.ts and packages/themes/neutral/src/
// {neutralTheme.ts,neutralPaletteRefs.generated.ts}.
export const neutral = {
  light: {surface: '#ffffff', primary: '#000000', secondary: '#474747', border: '#00000014'},
  dark: {surface: '#262626', primary: '#ffffff', secondary: '#9e9e9e', border: '#ffffff1a'},
};

const padding = {compact: '4px 8px', balanced: '8px 12px', spacious: '12px 16px'};

export function referenceHeader(density, dividers, {primary, secondary, border}) {
  // Same caller text as the showcase; these are not upstream named examples.
  if (density === null) return '<table><thead><tr><th scope="col">Hours</th></tr></thead></table>';

  const rule = `1px solid ${border}`;
  const columnRules = dividers === 'columns' || dividers === 'grid';
  const headers = ['Metric', 'Q1'].map((text, index, labels) => {
    const style = [
      `padding:${padding[density]}`, 'box-sizing:border-box',
      'font-size:14px', 'font-weight:600', `color:${secondary}`, 'text-align:start',
      'overflow:hidden', 'text-overflow:ellipsis', 'white-space:nowrap', 'max-width:0',
      `border-bottom:${rule}`,
    ];
    if (columnRules) {
      style.push(`border-inline-end:${rule}`);
      if (index === labels.length - 1) style.push('border-inline-end-width:0');
    }
    return `<th scope="col" style="${style.join(';')}">${text}</th>`;
  }).join('');
  const tableStyle = `width:100%;border-collapse:collapse;border-spacing:0;table-layout:auto;font-family:inherit;color:${primary}`;
  return `<table style="${tableStyle}"><thead><tr>${headers}</tr></thead></table>`;
}
