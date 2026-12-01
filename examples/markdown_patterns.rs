//! Offline inputs from the pinned Markdown templates and documentation.
use std::collections::HashMap;

use astryx_dioxus::{
    Center, CitationSource, HeadingLevel, Markdown, MarkdownAutolink, MarkdownComponents,
    MarkdownDensity, MarkdownMathRenderProps, STYLES, Text, TextDisplay,
};
use dioxus::prelude::*;

#[path = "showcase/use_streaming_text.rs"]
mod use_streaming_text;
use use_streaming_text::UseStreamingTextExamples;

const SHOWCASE: &str = "# Markdown Demo

Renders **markdown** with *design-system-consistent* styling.

## Features

- Headings mapped to the Astryx type scale
- **Bold**, *italic*, and ~~strikethrough~~ text
- [Links](https://example.com) with external detection

> Block quote indented text";

const COMPACT: &str = "## Design Tokens

Tokens are the **shared language** between design and code.

```typescript
const tokens = {
  primary: '#0066FF',
  spacing: '8px',
};
```

- **Composable** — small pieces
- **Accessible** — built-in a11y

> Opinionated enough for consistency, *flexible* enough for edge cases.";

const DATA_TABLE: &str = "## Comparison Table

| Feature | React | Vue | Svelte |
|:--------|:-----:|:---:|-------:|
| Virtual DOM | Yes | Yes | No |
| Bundle Size | ~40KB | ~30KB | ~2KB |
| TypeScript | Native | Plugin | Native |
| Learning Curve | Medium | Easy | Easy |";

// The pinned template has code and tasks, but no table or quote despite its catalog description.
const RICH: &str = "# Markdown Demo

Renders **markdown** with *Astryx* styling.

## Features

- **Bold**, *italic*, `code`
- [Links](https://example.com)

```typescript
interface User {name: string;}
```

- [x] Parser
- [ ] Stories";

const CITED: &str = "## Tokyo Overview

Tokyo is the capital of Japan with a population of over 14 million[abc1].
It's the most populous metropolitan area in the world[def2][ghi3].

### Key Facts

- Population: 13.96 million (city proper)[abc1]
- Metro area: 37.4 million[def2]
- GDP: $1.93 trillion[jkl4]";

fn cited_sources() -> HashMap<String, CitationSource> {
    [
        (
            "abc1",
            "Tokyo - Wikipedia",
            "https://en.wikipedia.org/wiki/Tokyo",
            Some("https://en.wikipedia.org/favicon.ico"),
        ),
        (
            "def2",
            "Japan Statistics Bureau - Population",
            "https://www.stat.go.jp/english/",
            None,
        ),
        (
            "ghi3",
            "World Population Review",
            "https://worldpopulationreview.com/world-cities/tokyo-population",
            None,
        ),
        (
            "jkl4",
            "Reuters — Tokyo GDP",
            "https://www.reuters.com/markets/",
            Some("https://www.reuters.com/favicon.ico"),
        ),
        (
            "mno5",
            "UN Urbanization Prospects",
            "https://population.un.org/wup/",
            None,
        ),
    ]
    .into_iter()
    .map(|(id, title, url, src)| {
        (
            id.to_owned(),
            CitationSource {
                title: Some(title.to_owned()),
                url: Some(url.to_owned()),
                src: src.map(str::to_owned),
                icon: None,
            },
        )
    })
    .collect()
}

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let math = MarkdownComponents {
        math: Some(Callback::new(|props: MarkdownMathRenderProps| {
            rsx! {
                MathExpression { value: props.value, display: props.display }
            }
        })),
        ..MarkdownComponents::default()
    };
    rsx! {
        document::Style { "{STYLES}" }
        main { style: "font-family:var(--font-family-body);color:var(--color-text-primary)",
            section { aria_label: "Markdown Showcase",
                Center { style: "width:400px;max-width:100%", Markdown { source: SHOWCASE } }
            }
            section { aria_label: "Markdown Compact AI Response",
                Center { style: "max-width:450px", Markdown { source: COMPACT,
                    density: MarkdownDensity::Compact, heading_level_start: HeadingLevel::Three,
                } }
            }
            section { aria_label: "Markdown — Data Table",
                Center { style: "width:100%;max-width:450px", Markdown { source: DATA_TABLE } }
            }
            section { aria_label: "Markdown — Rich Content",
                Center { style: "width:100%;max-width:450px", Markdown { source: RICH } }
            }
            section { aria_label: "Markdown — Cited Content",
                Center { style: "width:100%;max-width:450px", Markdown { source: CITED,
                    sources: cited_sources(), density: MarkdownDensity::Compact,
                    heading_level_start: HeadingLevel::Three,
                } }
            }
            section { aria_label: "Inline display",
                Text {
                    "This description includes "
                    Markdown { display: TextDisplay::Inline, source: "`inline code` and **bold text**" }
                    "."
                }
            }
            section { aria_label: "GFM autolinks",
                Markdown { autolink: Some(MarkdownAutolink::Gfm),
                    source: "Visit https://example.com or email contact@example.com. You can also bracket links: <https://docs.example.com>." }
            }
            section { aria_label: "Math renderer",
                Markdown { components: math, source: "Inline $x_1 + y$ and display math:\n\n$$\n\\sum_i x_i\n$$" }
            }
            UseStreamingTextExamples {}
        }
    }
}

// The example typesets the two documented expressions as native MathML.
// An application can delegate a larger grammar to its own typesetter.
#[component]
fn MathExpression(value: String, display: TextDisplay) -> Element {
    match (display, value.as_str()) {
        (TextDisplay::Inline, "x_1 + y") => rsx! {
            math { "aria-label": "x subscript 1 plus y",
                msub { mi { "x" } mn { "1" } }
                mo { "+" }
                mi { "y" }
            }
        },
        (TextDisplay::Block, "\\sum_i x_i") => rsx! {
            math { "display": "block", "aria-label": "Sum over i of x subscript i",
                munder { mo { "∑" } mi { "i" } }
                msub { mi { "x" } mi { "i" } }
            }
        },
        _ => rsx! { span { "{value}" } },
    }
}
