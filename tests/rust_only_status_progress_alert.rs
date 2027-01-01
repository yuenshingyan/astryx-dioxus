use dioxus::core::consume_context_from_scope;
use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{
    AlertDialog, InfoTip, ProgressBar, ProgressBarMark, ProgressBarState, StatusDot,
    StatusDotVariant,
};

#[derive(Clone, Copy)]
enum Stage {
    Starting,
    Working,
    Waiting,
    Resumed,
}

#[component]
fn Surfaces() -> Element {
    let stage = use_signal(|| Stage::Starting);
    use_context_provider(|| stage);
    let (progress, alert_open, tip_label, tip_text, status_text) = match stage() {
        Stage::Starting => (
            ProgressBarState::marked(4.0, 20.0, vec![ProgressBarMark::new(10.0, "Proof ready")]),
            false,
            "Delivery help",
            "A proof follows",
            Some("Queued".to_owned()),
        ),
        Stage::Working => (
            ProgressBarState::marked(12.0, 20.0, vec![ProgressBarMark::new(10.0, "Proof ready")]),
            true,
            "",
            "Proof awaiting review",
            Some("In review".to_owned()),
        ),
        Stage::Waiting => (ProgressBarState::Indeterminate, false, "", " ", None),
        Stage::Resumed => (
            ProgressBarState::value(75.0),
            true,
            "More about delivery",
            "Delivery resumed",
            Some("In transit".to_owned()),
        ),
    };
    rsx! {
        ProgressBar { label: "Delivery", state: progress, has_value_label: true }
        InfoTip { label: tip_label, content: tip_text }
        StatusDot { variant: StatusDotVariant::SUCCESS, label: "Delivery status", tooltip: status_text }
        AlertDialog { is_open: alert_open, on_open_change: |_| {}, title: "Review proof?", description: "Review the delivery proof.", action_label: "Review", on_action: |_| {} }
    }
}

fn render_stage(dom: &mut VirtualDom, stage: Stage) -> String {
    dom.in_runtime(|| {
        let mut stage_signal = consume_context_from_scope::<Signal<Stage>>(ScopeId::APP)
            .expect("fixture stage signal");
        stage_signal.set(stage);
    });
    dom.render_immediate_to_vec();
    render(dom)
}

fn opening_tag<'a>(html: &'a str, attribute: &str) -> &'a str {
    html.split('<')
        .filter_map(|tag| tag.split_once('>'))
        .map(|(opening, _)| opening)
        .find(|opening| opening.contains(attribute))
        .expect(attribute)
}

#[test]
fn live_targets_and_disclosures_keep_their_ssr_contract_through_mode_changes() {
    let mut dom = VirtualDom::new(Surfaces);
    dom.rebuild_in_place();
    let starting = render(&dom);
    let first_mark = opening_tag(&starting, "aria-label=\"Proof ready\"");
    let mark_id = first_mark
        .split_once("data-astryx-progress-mark-id=\"")
        .and_then(|(_, rest)| rest.split_once('"'))
        .expect("keyed mark identifier")
        .0;
    assert!(first_mark.contains("data-placement=\"track\""));
    assert!(starting.contains("aria-valuetext=\"20%\""));

    let working = render_stage(&mut dom, Stage::Working);
    let moving_mark = opening_tag(&working, "aria-label=\"Proof ready\"");
    assert!(moving_mark.contains("data-placement=\"fill\""));
    assert!(moving_mark.contains(&format!("data-astryx-progress-mark-id=\"{mark_id}\"")));
    assert!(working.contains("aria-valuenow=\"12\""));
    assert!(working.contains("aria-valuetext=\"60%\""));
    assert!(working.contains("--_progress-bar-fill:60%"));
    assert!(working.contains("aria-label=\"More information\""));
    assert!(working.contains("Proof awaiting review"));
    assert!(opening_tag(&working, "role=\"alertdialog\"").contains("data-alert-cycle=\"1\""));

    let waiting = render_stage(&mut dom, Stage::Waiting);
    assert!(waiting.contains("data-mode=\"indeterminate\""));
    assert!(!waiting.contains("aria-valuenow"));
    assert!(!waiting.contains("aria-valuetext"));
    assert!(!waiting.contains("data-astryx-progress-mark-id"));
    assert!(!opening_tag(&waiting, "data-astryx-info-tip-id").contains("aria-describedby"));
    assert!(!waiting.contains("role=\"tooltip\""));
    let status = opening_tag(&waiting, "aria-label=\"Delivery status\"");
    assert!(status.contains("role=\"img\""));
    assert!(!status.contains("data-astryx-status-tooltip-id"));
    assert!(!status.contains("tabindex"));
    assert!(opening_tag(&waiting, "role=\"alertdialog\"").contains("data-open=\"false\""));

    let resumed = render_stage(&mut dom, Stage::Resumed);
    assert!(resumed.contains("aria-valuetext=\"75%\""));
    assert!(resumed.contains("aria-label=\"More about delivery\""));
    assert!(
        opening_tag(&resumed, "aria-label=\"Delivery status\"")
            .contains("data-astryx-status-tooltip-id")
    );
    let alert = opening_tag(&resumed, "role=\"alertdialog\"");
    assert!(alert.contains("data-open=\"true\""));
    assert!(alert.contains("data-alert-cycle=\"2\""));
}
