use super::{ImageMode, ImageSampleRegion};

pub(super) const SAMPLE_SIZE: u32 = 10;
pub(super) const SAMPLE_BYTES: usize = (SAMPLE_SIZE * SAMPLE_SIZE * 4) as usize;

pub(super) fn rounded_crop(
    region: Option<ImageSampleRegion>,
    width: u32,
    height: u32,
) -> Option<[f64; 4]> {
    let region = region.unwrap_or(ImageSampleRegion {
        x: 0.0,
        y: 0.0,
        width: 1.0,
        height: 1.0,
    });
    let (width, height) = (f64::from(width), f64::from(height));
    let sw = (region.width * width).round();
    let sh = (region.height * height).round();
    if sw == 0.0 || sh == 0.0 {
        return None;
    }
    Some([
        (region.x * width).round(),
        (region.y * height).round(),
        sw,
        sh,
    ])
}

pub(super) fn sample_mode(rgba: &[u8; SAMPLE_BYTES], threshold: f64) -> ImageMode {
    let mut totals = [0_u32; 3];
    for pixel in rgba.as_chunks::<4>().0 {
        totals[0] += u32::from(pixel[0]);
        totals[1] += u32::from(pixel[1]);
        totals[2] += u32::from(pixel[2]);
    }
    // Linearize the channel averages, not individual pixels. The upstream split
    // uses its perceptual lightness exponent and does not weight by alpha.
    let [r, g, b] = totals
        .map(|total| (f64::from(total) / f64::from(SAMPLE_SIZE * SAMPLE_SIZE * 255)).powf(2.4));
    let luminance = 0.2126729 * r + 0.7151522 * g + 0.072175 * b;
    if luminance.powf(0.56) > threshold {
        ImageMode::Light
    } else {
        ImageMode::Dark
    }
}

#[cfg(test)]
mod tests {
    use super::{ImageMode, ImageSampleRegion, SAMPLE_BYTES, rounded_crop, sample_mode};

    #[test]
    fn rounds_each_crop_coordinate_and_rejects_zero_pixel_dimensions() {
        let region = ImageSampleRegion {
            x: 0.5,
            y: 0.5,
            width: 0.5,
            height: 0.5,
        };
        assert_eq!(rounded_crop(None, 5, 9), Some([0.0, 0.0, 5.0, 9.0]));
        assert_eq!(rounded_crop(Some(region), 5, 9), Some([3.0, 5.0, 3.0, 5.0]));
        assert_eq!(rounded_crop(Some(region), 0, 9), None);
        assert_eq!(
            rounded_crop(
                Some(ImageSampleRegion {
                    height: 0.05,
                    ..region
                }),
                5,
                9
            ),
            None
        );
    }

    #[test]
    fn uses_perceptual_lightness_and_a_strict_threshold() {
        let mut pixels = [0; SAMPLE_BYTES];
        assert_eq!(sample_mode(&pixels, 0.0), ImageMode::Dark);
        for pixel in pixels.as_chunks_mut::<4>().0 {
            pixel.copy_from_slice(&[255, 0, 0, 255]);
        }
        assert_eq!(sample_mode(&pixels, 0.5), ImageMode::Dark);
        assert_eq!(sample_mode(&pixels, 0.4), ImageMode::Light);
        for pixel in pixels.as_chunks_mut::<4>().0 {
            pixel.copy_from_slice(&[0, 0, 255, 255]);
        }
        assert_eq!(sample_mode(&pixels, 0.3), ImageMode::Dark);
        for pixel in pixels.as_chunks_mut::<4>().0 {
            pixel.copy_from_slice(&[255, 255, 255, 0]);
        }
        assert_eq!(sample_mode(&pixels, 0.5), ImageMode::Light);
    }

    #[test]
    fn averages_channels_before_linearizing() {
        let mut pixels = [0; SAMPLE_BYTES];
        for pixel in pixels.as_chunks_mut::<4>().0.iter_mut().take(50) {
            pixel.copy_from_slice(&[255, 255, 255, 255]);
        }
        assert_eq!(sample_mode(&pixels, 0.45), ImageMode::Dark);
        assert_eq!(sample_mode(&pixels, 0.38), ImageMode::Light);
    }
}
