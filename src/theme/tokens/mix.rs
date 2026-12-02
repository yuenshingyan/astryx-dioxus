// Adapted from Meta Astryx theme/tokens.ts and utils/color.ts at
// 476a3153417dbf75c565f7df05b0784e94ddd59e. See THIRD_PARTY_NOTICES.md.

pub(super) fn mix_srgb(first: &str, second: &str) -> Option<String> {
    let (first, p1) = mix_component(first)?;
    let (second, p2) = mix_component(second)?;
    let (p1, p2) = match (p1, p2) {
        (Some(a), Some(b)) => (a, b),
        (Some(a), None) => (a, 100.0 - a),
        (None, Some(b)) => (100.0 - b, b),
        (None, None) => (50.0, 50.0),
    };
    let sum = p1 + p2;
    if sum <= 0.0 {
        return None;
    }
    let w1 = p1 / sum * first.alpha;
    let w2 = p2 / sum * second.alpha;
    let alpha = w1 + w2;
    let [r, g, b] = std::array::from_fn(|i| {
        if alpha == 0.0 {
            0
        } else {
            ((w1 * first.rgb[i] + w2 * second.rgb[i]) / alpha).round() as u8
        }
    });
    let alpha = alpha * (sum / 100.0).min(1.0);
    Some(if alpha >= 1.0 {
        format!("#{r:02X}{g:02X}{b:02X}")
    } else {
        let rounded = (alpha * 10_000.0).round() / 10_000.0;
        format!("rgba({r}, {g}, {b}, {rounded})")
    })
}

fn mix_component(value: &str) -> Option<(Color, Option<f64>)> {
    if let Some((color, percentage)) = value.rsplit_once(char::is_whitespace)
        && let Some(percentage) = percentage.strip_suffix('%').and_then(number)
        && percentage >= 0.0
    {
        return Some((Color::parse(color.trim_end())?, Some(percentage)));
    }
    Some((Color::parse(value)?, None))
}

struct Color {
    rgb: [f64; 3],
    alpha: f64,
}

impl Color {
    fn parse(value: &str) -> Option<Self> {
        let lower = value.to_ascii_lowercase();
        match lower.as_str() {
            "transparent" => Some(Self {
                rgb: [0.0; 3],
                alpha: 0.0,
            }),
            "black" => Some(Self {
                rgb: [0.0; 3],
                alpha: 1.0,
            }),
            "white" => Some(Self {
                rgb: [255.0; 3],
                alpha: 1.0,
            }),
            _ => {
                if let Some(hex) = lower.strip_prefix('#') {
                    return Self::hex(hex);
                }
                let body = lower
                    .strip_prefix("rgb(")
                    .or_else(|| lower.strip_prefix("rgba("))?;
                Self::rgb(body.strip_suffix(')')?)
            }
        }
    }

    fn hex(hex: &str) -> Option<Self> {
        if !hex.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return None;
        }
        let stride = match hex.len() {
            3 | 4 => 1,
            6 | 8 => 2,
            _ => return None,
        };
        let channel = |i: usize| {
            u8::from_str_radix(hex.get(i * stride..(i + 1) * stride)?, 16)
                .ok()
                .map(|value| f64::from(value) * if stride == 1 { 17.0 } else { 1.0 })
        };
        Some(Self {
            rgb: [channel(0)?, channel(1)?, channel(2)?],
            alpha: channel(3).map_or(1.0, |value| value / 255.0),
        })
    }

    fn rgb(body: &str) -> Option<Self> {
        let mut parts = body
            .split(|ch: char| ch.is_whitespace() || matches!(ch, ',' | '/'))
            .filter(|part| !part.is_empty());
        let rgb = [
            color_component(parts.next()?, 255.0)?,
            color_component(parts.next()?, 255.0)?,
            color_component(parts.next()?, 255.0)?,
        ];
        let alpha = match parts.next() {
            Some(alpha) => color_component(alpha, 1.0)?,
            None => 1.0,
        };
        (parts.next().is_none()).then_some(Self { rgb, alpha })
    }
}

fn color_component(value: &str, max: f64) -> Option<f64> {
    let value = if let Some(percent) = value.strip_suffix('%') {
        number(percent)? / 100.0 * max
    } else {
        number(value)?
    };
    Some(value.clamp(0.0, max))
}

fn number(value: &str) -> Option<f64> {
    value.parse::<f64>().ok().filter(|value| value.is_finite())
}
