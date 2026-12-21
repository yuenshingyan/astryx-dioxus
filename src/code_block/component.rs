use dioxus::core::current_scope_id;
use dioxus::prelude::*;

use crate::utils::is_renderable::is_renderable;
use crate::{
    ButtonSize, ButtonVariant, Icon, IconButton, IconSize, SizeValue, SyntaxTheme,
    SyntaxThemeDefinition, VisuallyHidden,
};

use super::grammar::{CodeLanguage, CodeTokenizer, Grammar};
use super::highlight_ranges::{
    CodeBlockHighlightMode, CodeHighlightObserver, HighlightSupport, range_spec,
};
use super::tokenizer::{CustomTokens, DiffLineKind, Lexer, classify_diff_line};

const COPY_FAILED: &str = "Failed to copy value to clipboard.";

/// Typography scale for a code block.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CodeBlockSize {
    /// Supporting text size.
    Small,
    /// Code text size.
    #[default]
    Medium,
}

/// Surface treatment for a code block.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CodeBlockContainer {
    /// Muted surface with a border and rounded corners.
    #[default]
    Card,
    /// Transparent, borderless surface for use inside an existing container.
    Section,
}

/// Reason a Code Block could not copy its source. Never rendered to the user.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CodeBlockCopyError {
    /// Clipboard API rejection with the browser's error message.
    Rejected(String),
    /// The renderer could not run the clipboard operation.
    Unavailable,
}

/// Additional Code Block settings that don't change the existing props structs.
#[derive(Clone, Default, PartialEq)]
pub struct CodeBlockOptions {
    /// Typography scale, defaulting to medium.
    pub size: CodeBlockSize,
    /// Surface treatment, defaulting to card.
    pub container: CodeBlockContainer,
    /// Syntax paint path, defaulting to automatic feature detection.
    pub highlight_mode: CodeBlockHighlightMode,
    /// Opt-in language value. When set, it supersedes the built-in identifier.
    pub language_value: Option<CodeLanguage>,
    /// Legacy tokenizer. Prefer `create_code_language`; this callback takes precedence when supplied.
    pub tokenizer: Option<CodeTokenizer>,
    /// Override the syntax palette for this block only.
    pub syntax_theme: Option<SyntaxThemeDefinition>,
    /// Called after the original source was written to the clipboard.
    pub on_copy: Option<EventHandler<()>>,
    /// Called once per failed clipboard operation, with the error for the caller only.
    pub on_copy_error: Option<EventHandler<CodeBlockCopyError>>,
}

enum CopyFeedback {
    Idle,
    Pending,
    Succeeded(String),
    Failed(String),
}

/// Source display with optional unified diff, line gutter, and exact-source copy.
#[component]
pub fn CodeBlock(
    code: String,
    #[props(default)] title: Option<String>,
    #[props(default)] has_line_numbers: bool,
    #[props(default = 1)] start_line_number: u32,
    #[props(default)] highlight_lines: Vec<u32>,
    /// Present unified diff markers in a separate column without changing the source.
    #[props(default)]
    is_diff: bool,
    /// Allow disclosure when a title or language label is visible.
    #[props(default)]
    is_collapsible: bool,
    /// Minimum number of source lines required for disclosure.
    #[props(default = 10)]
    collapsible_threshold: usize,
    /// Accessible name when the disclosure has no visible label.
    #[props(default = "Code".to_owned())]
    disclosure_label: String,
    #[props(default)] is_wrapped: bool,
    #[props(default)] max_height: Option<SizeValue>,
    /// Preferred inline size. When omitted, size to the source with a 400px
    /// minimum that shrinks to fit the containing block.
    #[props(default)]
    width: Option<SizeValue>,
    #[props(default = true)] has_copy_button: bool,
    /// Caller-owned actions shown before Copy, outside the disclosure control.
    #[props(default)]
    end_content: Option<Element>,
    #[props(default = "Copy code".to_owned())] copy_label: String,
    #[props(default = "Copied code".to_owned())] copied_message: String,
    #[props(default = COPY_FAILED.to_owned())] copy_error_message: String,
) -> Element {
    render_block(
        CodeBlockProps {
            code,
            title,
            has_line_numbers,
            start_line_number,
            highlight_lines,
            is_diff,
            is_collapsible,
            collapsible_threshold,
            disclosure_label,
            is_wrapped,
            max_height,
            width,
            has_copy_button,
            end_content,
            copy_label,
            copied_message,
            copy_error_message,
        },
        "plaintext",
        true,
        false,
        CodeBlockOptions::default(),
    )
}

/// Code Block with an explicit built-in language identifier. Unknown identifiers
/// retain their label but render plain source. All other options use `CodeBlockProps`.
#[component]
pub fn CodeBlockWithLanguage(
    language: String,
    block: CodeBlockProps,
    /// Show the language (or diff) label. Plaintext alone has no label.
    #[props(default = true)]
    has_language_label: bool,
) -> Element {
    render_block(
        block,
        &language,
        has_language_label,
        true,
        CodeBlockOptions::default(),
    )
}

/// Code Block with opt-in presentation, syntax theme, and clipboard callbacks.
#[component]
pub fn CodeBlockWithOptions(
    block: CodeBlockProps,
    #[props(default)] language: String,
    #[props(default = true)] has_language_label: bool,
    #[props(default)] options: CodeBlockOptions,
) -> Element {
    render_block(block, &language, has_language_label, true, options)
}

fn render_block(
    block: CodeBlockProps,
    language: &str,
    has_language_label: bool,
    has_language_attribute: bool,
    options: CodeBlockOptions,
) -> Element {
    let CodeBlockOptions {
        size,
        container,
        highlight_mode,
        language_value,
        tokenizer,
        syntax_theme,
        on_copy,
        on_copy_error,
    } = options;
    let language_name = language_value.as_ref().map_or(language, CodeLanguage::name);
    let language_name = if language_name.is_empty() {
        "plaintext"
    } else {
        language_name
    };
    let language = language_value
        .as_ref()
        .map_or(language_name, CodeLanguage::identifier);
    let tokenizer = tokenizer.or_else(|| language_value.as_ref().and_then(CodeLanguage::tokenizer));
    let CodeBlockProps {
        code,
        title,
        has_line_numbers,
        start_line_number,
        highlight_lines,
        is_diff,
        is_collapsible,
        collapsible_threshold,
        disclosure_label,
        is_wrapped,
        max_height,
        width,
        has_copy_button,
        end_content,
        copy_label,
        copied_message,
        copy_error_message,
    } = block;
    let grammar = if tokenizer.is_some() {
        None
    } else if let Some(value) = language_value.as_ref() {
        value.grammar()
    } else {
        Grammar::for_identifier(language)
    };
    let mut lexer = grammar.map(Lexer::new);
    let mut copy_feedback = use_signal(|| CopyFeedback::Idle);
    let style = match max_height {
        Some(value) => format!("max-block-size:{}", value.as_css()?),
        None => String::new(),
    };
    let width = width.map(|value| value.as_css()).transpose()?;
    let has_intrinsic_width = width
        .as_deref()
        .is_none_or(|width| width.trim().eq_ignore_ascii_case("fit-content"));
    // A final line terminator belongs to the preceding row, not to a new gutter entry.
    let lines: Vec<_> = if code.is_empty() {
        vec![""]
    } else {
        code.split_terminator('\n').collect()
    };
    let rows: Vec<_> = lines
        .iter()
        .enumerate()
        .map(|(index, &line)| {
            let kind = is_diff.then(|| classify_diff_line(&lines, index));
            let (marker, text) = match kind {
                Some(DiffLineKind::Added | DiffLineKind::Removed) => line.split_at(1),
                Some(DiffLineKind::Context) => line
                    .strip_prefix(' ')
                    .map_or(("", line), |rest| (" ", rest)),
                _ => ("", line),
            };
            (kind, marker, text)
        })
        .collect();
    let mut custom_tokens = tokenizer.map(|tokenize| {
        let source = if is_diff {
            rows.iter()
                .map(|(kind, _, text)| {
                    if matches!(kind, Some(DiffLineKind::Header)) {
                        ""
                    } else {
                        *text
                    }
                })
                .collect::<Vec<_>>()
                .join("\n")
        } else {
            code.clone()
        };
        let tokens = tokenize.call((source.clone(), language_name.to_owned()));
        CustomTokens::new(&source, tokens)
    });
    let first = u64::from(start_line_number.max(1));
    let last_index = lines.len() - 1;
    let has_final_newline = code.ends_with('\n');
    let digits = (first + last_index as u64).to_string().len();
    let mut root_style = format!("--_code-block-digits:{digits}ch;");
    if let Some(width) = width {
        root_style.push_str("inline-size:");
        root_style.push_str(&width);
        root_style.push(';');
    }
    let copy_source = code.clone();
    let region_id = use_hook(|| format!("astryx-code-region-{}", current_scope_id().0));
    let mut collapsed = use_signal(|| false);
    let highlight_support = use_signal(HighlightSupport::default);
    let can_observe_highlights = !is_diff
        && (grammar.is_some() || tokenizer.is_some())
        && highlight_mode != CodeBlockHighlightMode::Spans;
    let uses_ranges = can_observe_highlights && highlight_support().use_ranges(highlight_mode);
    let language_label = if !has_language_label {
        None
    } else if is_diff {
        Some(if language_name == "plaintext" {
            "diff".to_owned()
        } else {
            format!("{language_name} diff")
        })
    } else {
        (language_name != "plaintext").then(|| language_name.to_owned())
    };
    let has_header = title.is_some() || language_label.is_some();
    let viewport_label = has_language_attribute.then(|| {
        language_label
            .as_deref()
            .unwrap_or(&disclosure_label)
            .to_owned()
    });
    let can_collapse = is_collapsible && has_header && lines.len() >= collapsible_threshold;
    if !can_collapse && *collapsed.peek() {
        collapsed.set(false);
    }
    let is_collapsed = can_collapse && collapsed();
    let header_text = match (title.as_deref(), language_label) {
        (Some(title), Some(label)) if !title.trim().is_empty() => format!("{title} — {label}"),
        (_, Some(label)) => label,
        (title, None) => title.unwrap_or_default().to_owned(),
    };
    let end_content = end_content.filter(is_renderable);
    let has_actions = has_copy_button || end_content.is_some();
    let feedback = copy_feedback.read();
    let (copy_name, copy_hint, glyph, icon_name) = match &*feedback {
        CopyFeedback::Failed(message) => (message, message, "failure", "close"),
        CopyFeedback::Succeeded(message) => (message, &copy_label, "success", "check"),
        _ => (&copy_label, &copy_label, "copy", "copy"),
    };
    let actions = has_actions.then(|| rsx! {
        div { class: "astryx-code-block__actions", {end_content}
            if has_copy_button {
                IconButton { label: copy_name.clone(), tooltip: copy_hint.clone(),
                    variant: ButtonVariant::Ghost, size: ButtonSize::Small, class: "astryx-code-block__copy",
                    style: "color:var(--color-syntax-comment,var(--color-text-secondary))",
                    icon: rsx! {
                        span { style: "display:inline-flex", "data-copy-glyph": glyph,
                            Icon { icon: icon_name, size: IconSize::Small, color: "inherit" }
                        }
                    },
                    onclick: move |_| {
                        if matches!(*copy_feedback.peek(), CopyFeedback::Pending) { return; }
                        copy_feedback.set(CopyFeedback::Pending);
                        let source = copy_source.clone();
                        let success = copied_message.clone();
                        let failure = copy_error_message.clone();
                        spawn(async move {
                            let eval = document::eval(include_str!("copy_code.js"));
                            let result = if eval.send(source).is_ok() {
                                match eval.join::<Option<String>>().await {
                                    Ok(None) => Ok(()),
                                    Ok(Some(error)) => Err(CodeBlockCopyError::Rejected(error)),
                                    Err(_) => Err(CodeBlockCopyError::Unavailable),
                                }
                            } else {
                                Err(CodeBlockCopyError::Unavailable)
                            };
                            match result {
                                Ok(()) => {
                                    copy_feedback.set(CopyFeedback::Succeeded(success));
                                    if let Some(on_copy) = on_copy { on_copy.call(()); }
                                }
                                Err(error) => {
                                    copy_feedback.set(CopyFeedback::Failed(failure));
                                    if let Some(on_copy_error) = on_copy_error { on_copy_error.call(error); }
                                }
                            }
                        });
                    },
                }
            }
        }
    });
    let (header_actions, corner_actions) = if has_header {
        (actions, None)
    } else {
        (None, actions)
    };
    let element = rsx! {
        div { class: "astryx-code-block", style: root_style,
            "data-size": match size { CodeBlockSize::Small => "sm", CodeBlockSize::Medium => "md" },
            "data-container": match container { CodeBlockContainer::Card => "card", CodeBlockContainer::Section => "section" },
            "data-language": has_language_attribute.then_some(language),
            "data-intrinsic-width": has_intrinsic_width.then_some("true"),
            "data-corner-actions": (!has_header && has_actions).then_some("true"),
            if has_header {
                div { class: "astryx-code-block__header", "data-numbered": has_line_numbers.then_some("true"),
                    if can_collapse {
                        button { r#type: "button", class: "astryx-code-block__disclosure",
                            "aria-expanded": (!is_collapsed).to_string(), "aria-controls": region_id.clone(),
                            "aria-label": header_text.trim().is_empty().then_some(disclosure_label),
                            onclick: move |_| collapsed.toggle(),
                            span { class: "astryx-code-block__chevron", "aria-hidden": "true", if is_collapsed { "›" } else { "⌄" } }
                            "{header_text}"
                        }
                    } else { span { "{header_text}" } }
                    {header_actions}
                }
            }
            if can_observe_highlights {
                CodeHighlightObserver { id: region_id.clone(), support: highlight_support }
            }
            pre { id: region_id, class: "astryx-code-block__pre", style, dir: "ltr", tabindex: 0, hidden: is_collapsed,
                "data-wrapped": is_wrapped.to_string(),
                "data-language": has_language_attribute.then_some(language),
                role: has_language_attribute.then_some("group"),
                "aria-label": viewport_label,
                code {
                    "data-syntax-base": grammar.map_or("variable", Grammar::base),
                    for (index, (kind, marker, line)) in rows.into_iter().enumerate() {
                        {
                            let number = first + index as u64;
                            let highlighted = highlight_lines.iter().any(|&line| u64::from(line) == number);
                            let newline = if index < last_index || has_final_newline { "\n" } else { "" };
                            let tokens = if matches!(kind, Some(DiffLineKind::Header)) {
                                if let Some(tokens) = custom_tokens.as_mut() { tokens.line(""); }
                                None
                            } else if let Some(tokens) = custom_tokens.as_mut() {
                                Some(tokens.line(line))
                            } else {
                                lexer.as_mut().map(|lexer| lexer.line(line))
                            };
                            let syntax_ranges = if uses_ranges {
                                tokens.as_deref().and_then(range_spec)
                            } else {
                                None
                            };
                            rsx! {
                                span { key: "{index}", class: "astryx-code-block__line",
                                    "data-diff": kind.map(DiffLineKind::as_str),
                                    "data-highlighted": highlighted.then_some("true"),
                                    if has_line_numbers {
                                        span { class: "astryx-code-block__number", "aria-hidden": "true", "data-number": "{number}" }
                                    }
                                    if kind.is_some() {
                                        span { class: "astryx-code-block__diff-marker", "{marker}" }
                                    }
                                    span { class: "astryx-code-block__source", dir: "auto", "data-syntax-ranges": syntax_ranges,
                                        if uses_ranges {
                                            "{line}"
                                        } else if let Some(tokens) = tokens {
                                            for (kind, text) in tokens {
                                                if let Some(kind) = kind {
                                                    span { "data-syntax-token": kind.as_str(), "{text}" }
                                                } else {
                                                    "{text}"
                                                }
                                            }
                                        } else {
                                            "{line}"
                                        }
                                    }
                                    // Keep source text exact without putting a line separator in
                                    // the source's dir=auto shaping span.
                                    "{newline}"
                                }
                            }
                        }
                    }
                }
            }
            {corner_actions}
            if has_copy_button {
                // Mount both live regions before updating either so a copy result
                // changes content without changing announcement priority in place.
                VisuallyHidden { "data-code-block-status": "", role: "status",
                    if let CopyFeedback::Succeeded(message) = &*feedback { "{message}" }
                }
                VisuallyHidden { "data-code-block-error": "", role: "alert",
                    if let CopyFeedback::Failed(message) = &*feedback { "{message}" }
                }
            }
        }
    };
    if let Some(theme) = syntax_theme {
        rsx! { SyntaxTheme { theme, {element} } }
    } else {
        element
    }
}
