// Adapted from Astryx useImageMode. See THIRD_PARTY_NOTICES.md.

#[cfg(target_arch = "wasm32")]
mod browser;
#[cfg(any(target_arch = "wasm32", test))]
mod sampling;

#[cfg(target_arch = "wasm32")]
use self::browser::use_browser_image_mode;

/// The detected luminance of an image or a region of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImageMode {
    /// A dark background, suitable for a light foreground.
    Dark,
    /// A light background, suitable for a dark foreground.
    Light,
}

/// A rectangle in normalized image coordinates, with its origin at the top left.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ImageSampleRegion {
    /// Left edge as a fraction of the image width.
    pub x: f64,
    /// Top edge as a fraction of the image height.
    pub y: f64,
    /// Positive fraction of the image width to sample.
    pub width: f64,
    /// Positive fraction of the image height to sample.
    pub height: f64,
}

#[cfg(any(target_arch = "wasm32", test))]
impl ImageSampleRegion {
    fn is_valid(self) -> bool {
        self.x >= 0.0
            && self.y >= 0.0
            && self.width > 0.0
            && self.height > 0.0
            && self.x + self.width <= 1.0
            && self.y + self.height <= 1.0
    }
}

/// Settings for [`use_image_mode`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UseImageModeOptions {
    /// Sample only this overlay area, or `None` to sample the entire image.
    pub region: Option<ImageSampleRegion>,
    /// Perceptual lightness split in `0.0..=1.0`, defaulting to `0.5`.
    /// Values strictly above it are light; values at or below it are dark.
    pub threshold: f64,
    /// Result when there is no image or sampling has not succeeded. Defaults to `None`.
    pub fallback: Option<ImageMode>,
}

impl Default for UseImageModeOptions {
    fn default() -> Self {
        Self {
            region: None,
            threshold: 0.5,
            fallback: None,
        }
    }
}

#[cfg(any(target_arch = "wasm32", test))]
#[derive(Clone, PartialEq)]
struct SampleRequest {
    src: String,
    region: Option<ImageSampleRegion>,
    threshold: f64,
}

#[cfg(any(target_arch = "wasm32", test))]
impl SampleRequest {
    fn new(src: Option<&str>, options: UseImageModeOptions) -> Option<Self> {
        let src = src.filter(|src| !src.trim().is_empty())?;
        if !(0.0..=1.0).contains(&options.threshold)
            || options.region.is_some_and(|region| !region.is_valid())
        {
            return None;
        }
        Some(Self {
            src: src.into(),
            region: options.region,
            threshold: options.threshold,
        })
    }
}

/// Detects whether an image is dark or light using `OffscreenCanvas` on the client.
/// Returns the fallback on the server, while loading, or if the source is absent,
/// the settings are invalid, or sampling fails (including CORS and network errors).
///
/// Pass the detected side to [`MediaTheme`] to theme a text overlay. Each source
/// change starts a new analysis, so this hook is not intended for video frames.
///
/// [`MediaTheme`]: crate::MediaTheme
pub fn use_image_mode(src: Option<&str>, options: UseImageModeOptions) -> Option<ImageMode> {
    #[cfg(target_arch = "wasm32")]
    {
        use_browser_image_mode(src, options)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = src;
        options.fallback
    }
}

#[cfg(test)]
mod tests {
    use super::{ImageMode, ImageSampleRegion, SampleRequest, UseImageModeOptions};

    #[test]
    fn absent_sources_and_invalid_thresholds_do_not_start_analysis() {
        for src in [None, Some(""), Some(" \t\n")] {
            assert!(SampleRequest::new(src, UseImageModeOptions::default()).is_none());
        }
        for threshold in [-0.1, 1.1, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert!(
                SampleRequest::new(
                    Some("photo.png"),
                    UseImageModeOptions {
                        threshold,
                        ..UseImageModeOptions::default()
                    }
                )
                .is_none()
            );
        }
        for threshold in [0.0, 0.5, 1.0] {
            assert!(
                SampleRequest::new(
                    Some("photo.png"),
                    UseImageModeOptions {
                        threshold,
                        ..UseImageModeOptions::default()
                    }
                )
                .is_some()
            );
        }
    }

    #[test]
    fn only_source_region_and_threshold_determine_request_identity() {
        let defaults = UseImageModeOptions::default();
        let src = Some("photo.png");
        let request = SampleRequest::new(src, defaults);
        assert!(request.is_some());
        assert!(
            request
                == SampleRequest::new(
                    src,
                    UseImageModeOptions {
                        fallback: Some(ImageMode::Dark),
                        ..defaults
                    },
                )
        );
        assert!(request != SampleRequest::new(Some("replacement.png"), defaults));
        assert!(
            request
                != SampleRequest::new(
                    src,
                    UseImageModeOptions {
                        region: Some(ImageSampleRegion {
                            x: 0.0,
                            y: 0.0,
                            width: 0.5,
                            height: 0.5,
                        }),
                        ..defaults
                    },
                )
        );
        assert!(
            request
                != SampleRequest::new(
                    src,
                    UseImageModeOptions {
                        threshold: 0.4,
                        ..defaults
                    },
                )
        );
    }

    #[test]
    fn normalized_regions_reject_nonfinite_empty_and_out_of_bounds_values() {
        let full = ImageSampleRegion {
            x: 0.0,
            y: 0.0,
            width: 1.0,
            height: 1.0,
        };
        assert!(full.is_valid());
        for region in [
            ImageSampleRegion { x: -0.1, ..full },
            ImageSampleRegion {
                y: f64::NAN,
                ..full
            },
            ImageSampleRegion { width: 0.0, ..full },
            ImageSampleRegion {
                height: -1.0,
                ..full
            },
            ImageSampleRegion {
                width: f64::INFINITY,
                ..full
            },
            ImageSampleRegion { x: 0.5, ..full },
            ImageSampleRegion { y: 0.5, ..full },
        ] {
            assert!(!region.is_valid());
            assert!(
                SampleRequest::new(
                    Some("photo.png"),
                    UseImageModeOptions {
                        region: Some(region),
                        ..UseImageModeOptions::default()
                    }
                )
                .is_none()
            );
        }
    }
}
