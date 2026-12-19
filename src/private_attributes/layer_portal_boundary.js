// Adapted from Meta Astryx privateAttributes/layerPortalBoundary.stylex.ts at
// 476a3153417dbf75c565f7df05b0784e94ddd59e. This owner alone names the mark.
const layerPortalBoundaryAttribute = 'data-astryx-layer-portal-boundary';
const rendererManagedRootProps = Object.freeze({[layerPortalBoundaryAttribute]: 'external'});
const isRendererManagedRoot = element => element.getAttribute(layerPortalBoundaryAttribute) === 'external';
