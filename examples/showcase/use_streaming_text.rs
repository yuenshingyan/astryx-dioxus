//! Offline adaptations of the pinned Streaming Response block and stories.

use astryx_dioxus::{
    Button, ButtonSize, ButtonVariant, Card, Markdown, SizeValue, SpacingStep, StreamingTextSpeed,
    Text, UseStreamingTextOptions, VStack, use_streaming_text,
};
use dioxus::core::Task;
use dioxus::prelude::*;

const SAMPLE_TEXT: &str = "Here is how you fetch a user in TypeScript:\n\nconst response = await fetch(\"/api/users/\" + id);\nconst user = await response.json();\n\nKey points:\n- Always check response.ok before parsing\n- Use AbortController for cancellation\n- Consider a useUser hook for React apps\n\nThis approach gives you type-safe API calls with proper error handling.";
const ASSISTANT_CHUNKS: &[&str] = &[
    "Astryx hooks keep behavior reusable ",
    "while components keep visuals consistent. ",
    "Streaming text arrives in bursts; ",
    "the hook smooths it into a steady reveal.",
];
const MARKDOWN_CHUNKS: &[&str] = &[
    "Here is an **assistant ",
    "response** with `inline ",
    "code` and [example ",
    "docs](https://example.com). Finish with the latest target.",
];

#[component]
pub(super) fn UseStreamingTextExamples() -> Element {
    rsx! {
        section { id: "use-streaming-text-examples",
            h2 { "useStreamingText" }
            VStack { gap: SpacingStep::Four,
                StreamDemo { id: "streaming-response", title: "useStreamingText — Streaming Response",
                    sample: Sample::Bursts(ASSISTANT_CHUNKS), interval_ms: 350,
                    speed: StreamingTextSpeed::Fast, preview: Preview::Assistant,
                }
                StreamDemo { id: "streaming-natural", title: "Natural", sample: Sample::Story(20), interval_ms: 50 }
                StreamDemo { id: "streaming-fast", title: "Fast", sample: Sample::Story(20), interval_ms: 50,
                    speed: StreamingTextSpeed::Fast,
                }
                StreamDemo { id: "streaming-instant", title: "Instant", sample: Sample::Story(20), interval_ms: 50,
                    speed: StreamingTextSpeed::Instant,
                }
                StreamDemo { id: "streaming-bursty", title: "Bursty chunks (large backlog)",
                    sample: Sample::Story(80), interval_ms: 200,
                }
                StreamDemo { id: "streaming-trickle", title: "Slow trickle", sample: Sample::Story(1), interval_ms: 100 }
                StreamDemo { id: "streaming-markdown", title: "Streaming Markdown", sample: Sample::Bursts(MARKDOWN_CHUNKS),
                    interval_ms: 350, speed: StreamingTextSpeed::Fast, preview: Preview::Markdown,
                }
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Sample {
    Story(usize),
    Bursts(&'static [&'static str]),
}

impl Sample {
    fn chunks(self) -> Vec<&'static str> {
        match self {
            // The pinned story input is ASCII, so these byte offsets are valid.
            Self::Story(size) => (0..SAMPLE_TEXT.len())
                .step_by(size)
                .map(|start| &SAMPLE_TEXT[start..(start + size).min(SAMPLE_TEXT.len())])
                .collect(),
            Self::Bursts(chunks) => chunks.to_vec(),
        }
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Preview {
    #[default]
    Story,
    Assistant,
    Markdown,
}

#[component]
fn StreamDemo(
    id: &'static str,
    title: &'static str,
    sample: Sample,
    interval_ms: u32,
    #[props(default)] speed: StreamingTextSpeed,
    #[props(default)] preview: Preview,
) -> Element {
    let (target, is_streaming, start) = use_fake_stream(sample, interval_ms, preview);
    let options =
        (speed != StreamingTextSpeed::Natural).then_some(UseStreamingTextOptions { speed });
    let displayed = use_streaming_text(&target.read(), is_streaming, options);
    let displayed_len = displayed.chars().count();
    let target_len = target.read().chars().count();
    let button_label = match (is_streaming, preview) {
        (true, _) => "Streaming…",
        (false, Preview::Assistant) => "Regenerate",
        (false, _) => "Start",
    };
    rsx! {
        section { id, aria_label: title, "data-streaming": "{is_streaming}",
            h3 { "{title}" }
            Card { width: SizeValue::from(420), max_width: SizeValue::from("100%"), padding: SpacingStep::Four,
                VStack { gap: SpacingStep::Three,
                    if preview == Preview::Assistant {
                        strong { "Assistant response" }
                    }
                    div { "data-streamed-text": "", "data-displayed-length": "{displayed_len}",
                        "data-target-length": "{target_len}",
                        if preview == Preview::Markdown {
                            Markdown { source: displayed }
                        } else {
                            Text { style: "white-space:pre-wrap", "{displayed}" }
                        }
                    }
                    if let Sample::Story(size) = sample {
                        p { "{speed:?} · {size} chars every {interval_ms}ms · {displayed_len} / {target_len} chars displayed" }
                    }
                    Button { label: button_label, size: ButtonSize::Small, variant: ButtonVariant::Secondary,
                        is_disabled: is_streaming && preview == Preview::Story,
                        onclick: move |_| start.call(()),
                    }
                }
            }
        }
    }
}

#[derive(Clone, Copy)]
struct DemoRun {
    clock: document::Eval,
    task: Task,
}

impl DemoRun {
    fn stop(self) {
        let _ = self.clock.send(());
        self.task.cancel();
    }
}

fn use_fake_stream(
    sample: Sample,
    interval_ms: u32,
    preview: Preview,
) -> (Signal<String>, bool, Callback<()>) {
    let mut run = use_signal(|| None::<DemoRun>);
    let mut target = use_signal(String::new);
    let mut is_streaming = use_signal(|| false);
    use_drop(move || {
        if let Some(run) = run.peek().as_ref() {
            run.stop();
        }
    });
    let start = use_callback(move |()| {
        if let Some(previous) = run.write().take() {
            previous.stop();
        }
        let chunks = sample.chunks();
        let grace_ms = if preview == Preview::Assistant {
            0
        } else {
            200
        };
        let mut clock = document::eval(
            r#"
            const [count, interval, grace] = await dioxus.recv();
            let index = 0;
            let timer = setTimeout(tick, interval);
            function tick() {
                if (index++ === count) {
                    dioxus.send(false);
                    return;
                }
                dioxus.send(true);
                timer = setTimeout(tick, index === count ? grace : interval);
            }
            try { await dioxus.recv(); }
            finally { clearTimeout(timer); }
            "#,
        );
        if clock.send((chunks.len(), interval_ms, grace_ms)).is_err() {
            return;
        }
        target.set(String::new());
        is_streaming.set(true);
        let task = spawn(async move {
            for chunk in chunks {
                if !matches!(clock.recv::<bool>().await, Ok(true)) {
                    break;
                }
                target.write().push_str(chunk);
            }
            let _ = clock.recv::<bool>().await;
            let _ = clock.send(());
            is_streaming.set(false);
            run.set(None);
        });
        run.set(Some(DemoRun { clock, task }));
    });
    (target, is_streaming(), start)
}
