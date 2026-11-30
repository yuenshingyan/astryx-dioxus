use super::define_syntax_theme::{SyntaxColor, SyntaxThemeDefinition, SyntaxTokenValue};

/// Community palettes explicitly listed in the pinned SyntaxTheme documentation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SyntaxThemePreset {
    OneDarkPro,
    Dracula,
    Monokai,
    Nord,
    TokyoNight,
    CatppuccinMocha,
    GitHubLight,
    GitHubDark,
    SolarizedLight,
    OneLight,
}

impl SyntaxThemePreset {
    /// Returns the preset's syntax palette.
    pub fn definition(self) -> SyntaxThemeDefinition {
        let (name, colors) = match self {
            Self::OneDarkPro => (
                "one-dark-pro",
                [
                    "#c678dd", "#98c379", "#5c6370", "#d19a66", "#61afef", "#e5c07b", "#e06c75",
                    "#56b6c2", "#d19a66", "#e06c75", "#d19a66", "#e06c75", "#abb2bf", "#282c34",
                ],
            ),
            Self::Dracula => (
                "dracula",
                [
                    "#ff79c6", "#f1fa8c", "#6272a4", "#bd93f9", "#50fa7b", "#8be9fd", "#f8f8f2",
                    "#ff79c6", "#bd93f9", "#ff79c6", "#50fa7b", "#66d9ef", "#f8f8f2", "#282a36",
                ],
            ),
            Self::Monokai => (
                "monokai",
                [
                    "#f92672", "#e6db74", "#75715e", "#ae81ff", "#a6e22e", "#66d9ef", "#f8f8f2",
                    "#f92672", "#ae81ff", "#f92672", "#a6e22e", "#66d9ef", "#f8f8f2", "#272822",
                ],
            ),
            Self::Nord => (
                "nord",
                [
                    "#81a1c1", "#a3be8c", "#616e88", "#b48ead", "#88c0d0", "#8fbcbb", "#d8dee9",
                    "#81a1c1", "#b48ead", "#81a1c1", "#8fbcbb", "#88c0d0", "#d8dee9", "#2e3440",
                ],
            ),
            Self::TokyoNight => (
                "tokyo-night",
                [
                    "#9d7cd8", "#9ece6a", "#565f89", "#ff9e64", "#7aa2f7", "#2ac3de", "#c0caf5",
                    "#89ddff", "#ff9e64", "#f7768e", "#bb9af7", "#73daca", "#9abdf5", "#1a1b26",
                ],
            ),
            Self::CatppuccinMocha => (
                "catppuccin-mocha",
                [
                    "#cba6f7", "#a6e3a1", "#6c7086", "#fab387", "#89b4fa", "#f9e2af", "#cdd6f4",
                    "#89dceb", "#fab387", "#f38ba8", "#f9e2af", "#94e2d5", "#bac2de", "#1e1e2e",
                ],
            ),
            Self::GitHubLight => (
                "github-light",
                [
                    "#cf222e", "#0a3069", "#6e7781", "#0550ae", "#8250df", "#953800", "#24292f",
                    "#cf222e", "#0550ae", "#116329", "#0550ae", "#0550ae", "#24292f", "#ffffff",
                ],
            ),
            Self::GitHubDark => (
                "github-dark",
                [
                    "#ff7b72", "#a5d6ff", "#8b949e", "#79c0ff", "#d2a8ff", "#ffa657", "#e6edf3",
                    "#ff7b72", "#79c0ff", "#7ee787", "#79c0ff", "#79c0ff", "#c9d1d9", "#0d1117",
                ],
            ),
            Self::SolarizedLight => (
                "solarized-light",
                [
                    "#859900", "#2aa198", "#93a1a1", "#d33682", "#268bd2", "#b58900", "#657b83",
                    "#859900", "#cb4b16", "#268bd2", "#b58900", "#268bd2", "#586e75", "#fdf6e3",
                ],
            ),
            Self::OneLight => (
                "one-light",
                [
                    "#a626a4", "#50a14f", "#a0a1a7", "#986801", "#4078f2", "#c18401", "#e45649",
                    "#0184bc", "#986801", "#e45649", "#986801", "#e45649", "#383a42", "#fafafa",
                ],
            ),
        };
        SyntaxThemeDefinition::new(
            name,
            colors.map(|value| SyntaxTokenValue::Color(SyntaxColor::preset(value))),
        )
    }
}
