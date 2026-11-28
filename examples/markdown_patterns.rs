//! Offline inputs from the pinned Markdown Showcase, Compact AI Response, and Rich Content templates.
use astryx_dioxus::{Center, HeadingLevel, Markdown, MarkdownDensity, STYLES};
use dioxus::prelude::*;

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

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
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
            section { aria_label: "Markdown Rich Content",
                Center { style: "width:100%;max-width:450px", Markdown { source: RICH } }
            }
        }
    }
}
