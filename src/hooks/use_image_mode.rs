// Adapted from Astryx useImageMode. See THIRD_PARTY_NOTICES.md.

use dioxus::prelude::{dioxus_core::Task, *};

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

#[derive(Clone, PartialEq)]
struct SampleRequest {
    src: String,
    region: Option<ImageSampleRegion>,
    threshold: f64,
}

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
    let request = SampleRequest::new(src, options);
    let mut result = use_signal(|| None::<(SampleRequest, ImageMode)>);
    let mut active_task = use_signal(|| None::<Task>);

    use_effect(use_reactive(&request, move |request| {
        if let Some(task) = active_task.write().take() {
            task.cancel();
        }
        if result.peek().is_some() {
            result.set(None);
        }
        let Some(request) = request else { return };
        let eval = document::eval(include_str!("use_image_mode.js"));
        let region = request.region.map(|r| [r.x, r.y, r.width, r.height]);
        if eval.send((&request.src, region, request.threshold)).is_ok() {
            let analysis = Analysis(eval);
            active_task.set(Some(spawn(async move {
                if let Some(mode) = analysis.finish().await {
                    result.set(Some((request, mode)));
                }
            })));
        }
    }));

    // Return fallback for a new request even before its effect has run.
    result
        .read()
        .as_ref()
        .filter(|(sampled, _)| request.as_ref() == Some(sampled))
        .map(|(_, mode)| *mode)
        .or(options.fallback)
}

struct Analysis(document::Eval);

impl Analysis {
    async fn finish(mut self) -> Option<ImageMode> {
        match self.0.recv::<Option<String>>().await.ok()?.as_deref() {
            Some("dark") => Some(ImageMode::Dark),
            Some("light") => Some(ImageMode::Light),
            _ => None,
        }
    }
}

impl Drop for Analysis {
    fn drop(&mut self) {
        // Acknowledge the result or abort the request if the owning task was canceled.
        let _ = self.0.send(());
    }
}

#[cfg(test)]
mod tests {
    use super::{ImageSampleRegion, SampleRequest, UseImageModeOptions};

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
