//! Geometry constants adapted from Astryx `Layer/layerViewportInset.stylex.ts`,
//! pin 476a3153417dbf75c565f7df05b0784e94ddd59e. See `THIRD_PARTY_NOTICES.md`.
//!
//! Symmetric position-try gutters and the viewport caps used by useLayer.

pub(crate) const GUTTER_BLOCK: &str = "calc(max(var(--spacing-4), env(safe-area-inset-top, 0px), env(safe-area-inset-bottom, 0px)) + max(var(--astryx-layer-inset-block-start, 0px), var(--astryx-layer-inset-block-end, 0px)))";
pub(crate) const GUTTER_BLOCK_FALLBACK: &str = "calc(var(--spacing-4) + max(var(--astryx-layer-inset-block-start, 0px), var(--astryx-layer-inset-block-end, 0px)))";
pub(crate) const GUTTER_INLINE: &str = "calc(max(var(--spacing-4), env(safe-area-inset-left, 0px), env(safe-area-inset-right, 0px)) + max(var(--astryx-layer-inset-inline-start, 0px), var(--astryx-layer-inset-inline-end, 0px)))";
pub(crate) const GUTTER_INLINE_FALLBACK: &str = "calc(var(--spacing-4) + max(var(--astryx-layer-inset-inline-start, 0px), var(--astryx-layer-inset-inline-end, 0px)))";

pub(crate) const MAX_INLINE_SIZE: &str = "calc(100vi - calc(max(var(--spacing-4), env(safe-area-inset-left, 0px)) + var(--astryx-layer-inset-inline-start, 0px)) - calc(max(var(--spacing-4), env(safe-area-inset-right, 0px)) + var(--astryx-layer-inset-inline-end, 0px)))";
pub(crate) const MAX_INLINE_SIZE_FALLBACK: &str = "calc(100vw - var(--spacing-4) - var(--spacing-4) - var(--astryx-layer-inset-inline-start, 0px) - var(--astryx-layer-inset-inline-end, 0px))";
pub(crate) const MAX_BLOCK_SIZE: &str = "min(calc(100dvb - calc(max(var(--spacing-4), env(safe-area-inset-top, 0px)) + var(--astryx-layer-inset-block-start, 0px)) - calc(max(var(--spacing-4), env(safe-area-inset-bottom, 0px)) + var(--astryx-layer-inset-block-end, 0px))), var(--_layer-keyboard-max-block-size, 100dvb))";
pub(crate) const MAX_BLOCK_SIZE_FALLBACK: &str = "min(calc(100vh - var(--spacing-4) - var(--spacing-4) - var(--astryx-layer-inset-block-start, 0px) - var(--astryx-layer-inset-block-end, 0px)), var(--_layer-keyboard-max-block-size, 100vh))";
