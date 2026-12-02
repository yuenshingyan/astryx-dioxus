// Pinned Meta Astryx 476a3153417dbf75c565f7df05b0784e94ddd59e.
// Bar geometry and third-series opacity: Theme/useThemeHookUsage.tsx (CLI templates).
// Series palette: theme/domainTokens/dataTokens.ts in packages/core/src.
// This is the data-viz adaptation, not a capture of the original accent-painted card.
export function referenceBars(mode) {
  const blue = '#0171E3';
  const neutral = {light: '#8494A3', dark: '#8C939B'}[mode];
  return `<svg xmlns="http://www.w3.org/2000/svg" width="300" height="120" viewBox="0 0 300 120">
    <rect x="24" y="20" width="64" height="80" rx="8" fill="${blue}"/>
    <rect x="118" y="48" width="64" height="52" rx="8" fill="${neutral}"/>
    <rect x="212" y="32" width="64" height="68" rx="8" fill="${blue}" opacity="0.72"/>
  </svg>`;
}
