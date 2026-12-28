// Adapted from Meta Astryx theme/themeMotion.ts and motionKnobs.ts at 476a3153417dbf75c565f7df05b0784e94ddd59e.

use std::fmt;
use std::str::FromStr;

use super::define_theme::ThemeTokens;

#[cfg(target_arch = "wasm32")]
pub(super) const REDUCED_MOTION_PROPERTY: &str = "--_astryx-reduced-motion";

/// The easing for entrances and moves. Exits use a separate curve.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MotionCharacter {
    /// Deceleration without overshoot.
    Crisp,
    /// The theme's standard easing (default).
    #[default]
    Standard,
    /// A small overshoot on entrances and moves.
    Expressive,
}

/// An unrecognized motion character in user-facing theme configuration.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InvalidMotionCharacter;

impl fmt::Display for InvalidMotionCharacter {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("Expected motion character crisp, standard, or expressive")
    }
}

impl std::error::Error for InvalidMotionCharacter {}

impl FromStr for MotionCharacter {
    type Err = InvalidMotionCharacter;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "crisp" => Ok(Self::Crisp),
            "standard" => Ok(Self::Standard),
            "expressive" => Ok(Self::Expressive),
            _ => Err(InvalidMotionCharacter),
        }
    }
}

const DURATIONS: [(&str, u16); 9] = [
    ("fast-min", 130),
    ("fast", 175),
    ("fast-max", 230),
    ("medium-min", 310),
    ("medium", 410),
    ("medium-max", 550),
    ("slow-min", 730),
    ("slow", 975),
    ("slow-max", 1300),
];

pub(super) fn motion_tokens(character: MotionCharacter, tempo: f64) -> ThemeTokens {
    let mut tokens = ThemeTokens::new();
    if tempo.is_finite() {
        let tempo = tempo.clamp(0.75, 1.5);
        for (suffix, base) in DURATIONS {
            tokens.insert(
                format!("--duration-{suffix}"),
                format!("{:.0}ms", (f64::from(base) * tempo).round()).into(),
            );
            tokens.insert(
                format!("--_astryx-pre-tempo-duration-{suffix}"),
                format!("{base}ms").into(),
            );
        }
        // A CSS reference to --duration-fast is resolved where it is declared.
        tokens.insert("--duration-exit".into(), "var(--duration-fast)".into());
        tokens.insert("--_astryx-motion-tempo".into(), tempo.to_string().into());
    }
    let ease = match character {
        MotionCharacter::Crisp => "cubic-bezier(0, 0, 0.2, 1)",
        MotionCharacter::Standard => "var(--ease-standard)",
        MotionCharacter::Expressive => "cubic-bezier(0.3, 1.2, 0.5, 1)",
    };
    tokens.insert("--ease-entrance".into(), ease.into());
    tokens.insert("--ease-move".into(), ease.into());
    tokens
}

#[cfg(test)]
mod tests {
    use super::{MotionCharacter, motion_tokens};

    #[test]
    fn tempo_is_continuous_and_character_only_changes_entrances_and_moves() {
        let crisp = motion_tokens(MotionCharacter::Crisp, 0.89);
        assert_eq!(crisp["--duration-fast"].resolve(false), "156ms");
        assert_eq!(
            crisp["--_astryx-pre-tempo-duration-fast"].resolve(false),
            "175ms"
        );
        assert_eq!(
            crisp["--ease-entrance"].resolve(false),
            "cubic-bezier(0, 0, 0.2, 1)"
        );
        assert!(!crisp.contains_key("--ease-exit"));
        let standard = motion_tokens(MotionCharacter::Standard, 0.1);
        assert_eq!(standard["--duration-fast"].resolve(false), "131ms");
        assert_eq!(
            standard["--ease-move"].resolve(false),
            "var(--ease-standard)"
        );
        let expressive = motion_tokens(MotionCharacter::Expressive, 2.0);
        assert_eq!(expressive["--duration-fast"].resolve(false), "263ms");
        assert_eq!(
            expressive["--ease-move"].resolve(false),
            "cubic-bezier(0.3, 1.2, 0.5, 1)"
        );
        assert!(
            !motion_tokens(MotionCharacter::Standard, f64::NAN).contains_key("--duration-fast")
        );
    }
}
