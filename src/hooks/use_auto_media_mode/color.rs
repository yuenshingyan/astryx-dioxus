#[derive(Clone, Copy)]
pub(super) struct Rgba {
    pub(super) rgb: [f64; 3],
    pub(super) alpha: f64,
}

impl Rgba {
    pub(super) fn from_pixel([red, green, blue, alpha]: [u8; 4]) -> Self {
        let unit = |channel| f64::from(channel) / 255.0;
        Self {
            rgb: [red, green, blue].map(unit),
            alpha: unit(alpha),
        }
    }

    pub(super) fn over(self, base: [f64; 3]) -> [f64; 3] {
        std::array::from_fn(|i| self.rgb[i] * self.alpha + base[i] * (1.0 - self.alpha))
    }
}

#[derive(Debug, PartialEq, Eq)]
pub(super) enum MediaChoice {
    Off,
    Dark,
    Light,
}

pub(super) fn choose(
    background: [f64; 3],
    [ambient, dark, light]: [Option<Rgba>; 3],
) -> Option<MediaChoice> {
    let (dark, light) = (dark?, light?);
    let contrast = |ink: Rgba| {
        let a = luminance(ink.over(background));
        let b = luminance(background);
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    };
    if ambient.is_some_and(|ink| contrast(ink) >= 3.0) {
        return Some(MediaChoice::Off);
    }
    if contrast(dark) >= contrast(light) {
        Some(MediaChoice::Dark)
    } else {
        Some(MediaChoice::Light)
    }
}

fn luminance([red, green, blue]: [f64; 3]) -> f64 {
    let linear = |channel: f64| {
        if channel <= 0.04045 {
            channel / 12.92
        } else {
            ((channel + 0.055) / 1.055).powf(2.4)
        }
    };
    linear(red) * 0.2126 + linear(green) * 0.7152 + linear(blue) * 0.0722
}

#[cfg(test)]
mod tests {
    use super::{MediaChoice, Rgba, choose};

    fn gray(value: u8, alpha: u8) -> Rgba {
        Rgba::from_pixel([value, value, value, alpha])
    }

    #[test]
    fn ambient_ink_must_reach_three_to_one_after_compositing() {
        let white = [1.0; 3];
        let dark = Some(gray(255, 255));
        let light = Some(gray(0, 255));
        assert_eq!(
            choose(white, [Some(gray(148, 255)), dark, light]),
            Some(MediaChoice::Off)
        );
        assert_eq!(
            choose(white, [Some(gray(149, 255)), dark, light]),
            Some(MediaChoice::Light)
        );
        assert_eq!(
            choose(white, [Some(gray(0, 106)), dark, light]),
            Some(MediaChoice::Light)
        );
    }

    #[test]
    fn on_colors_are_compared_over_the_composited_surface_and_ties_go_dark() {
        let surface = gray(255, 192).over(gray(0, 192).over([0.0; 3]));
        let reversed = gray(0, 192).over(gray(255, 192).over([0.0; 3]));
        let white = Some(gray(255, 255));
        let black = Some(gray(0, 255));
        assert_eq!(
            choose(surface, [None, black, white]),
            Some(MediaChoice::Dark)
        );
        assert_eq!(
            choose(surface, [None, white, black]),
            Some(MediaChoice::Light)
        );
        assert_eq!(
            choose(reversed, [None, black, white]),
            Some(MediaChoice::Light)
        );
        assert_eq!(
            choose(surface, [None, white, white]),
            Some(MediaChoice::Dark)
        );
        assert_eq!(choose(surface, [black, white, None]), None);
    }
}
