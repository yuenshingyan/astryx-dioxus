use std::{cell::Cell, env, process::Command, rc::Rc};

use dioxus::prelude::*;

use astryx_dioxus::{dev_warn, use_dev_warning, use_dev_warning_when};

const CHILD_ENV: &str = "ASTRYX_DEV_WARNING_CHILD";
const DEFAULT_MESSAGE: &str = "Missing a label. Pass label.";
const CONFLICT_MESSAGE: &str =
    "is_optional and is_required are mutually exclusive. Remove is_required.";

#[derive(Clone, Copy, Debug, PartialEq)]
enum Phase {
    Valid,
    Conflict,
    ConflictAgain,
    RevisedConflict,
    Resolved,
    Unmounted,
}

struct ProbeState {
    phase: Cell<Phase>,
    renders: Cell<usize>,
}

#[component]
fn WarningProbe(is_optional: bool, is_required: bool, phase: Phase) -> Element {
    let state = consume_context::<Rc<ProbeState>>();
    state.renders.set(state.renders.get() + 1);

    // A component can accept both flags, even though setting both is misuse.
    let (component, message) = match phase {
        Phase::Valid => ("InitialField", CONFLICT_MESSAGE),
        Phase::RevisedConflict => ("RevisedField", "Conflicting flags. Remove one."),
        _ => ("Field", CONFLICT_MESSAGE),
    };
    let () = use_dev_warning("DefaultField", DEFAULT_MESSAGE);
    let () = use_dev_warning_when(component, message, is_optional && is_required);
    rsx! { p { "Caller content" } }
}

fn app() -> Element {
    let phase = consume_context::<Rc<ProbeState>>().phase.get();
    match phase {
        Phase::Unmounted => rsx! { p { "Caller content" } },
        _ => rsx! {
            WarningProbe {
                is_optional: true,
                is_required: matches!(phase, Phase::Conflict | Phase::ConflictAgain | Phase::RevisedConflict),
                phase,
            }
        },
    }
}

fn exercise_public_apis() {
    let state = Rc::new(ProbeState {
        phase: Cell::new(Phase::Valid),
        renders: Cell::new(0),
    });
    let mut dom = VirtualDom::new(app);
    dom.provide_root_context(state.clone());
    dom.rebuild_in_place();

    for (phase, count) in [
        (Phase::Valid, 1),
        (Phase::Conflict, 2),
        (Phase::ConflictAgain, 3),
        (Phase::RevisedConflict, 4),
        (Phase::Resolved, 5),
        (Phase::Conflict, 6),
        (Phase::Unmounted, 6),
        (Phase::Conflict, 7),
    ] {
        if phase != Phase::Valid {
            state.phase.set(phase);
            dom.mark_dirty(ScopeId::APP);
            dom.render_immediate_to_vec();
        }
        assert_eq!(dioxus_ssr::render(&dom), "<p>Caller content</p>");
        eprintln!("Committed {phase:?}");
        dom.render_immediate_to_vec();
        dom.render_immediate_to_vec();
        assert_eq!(
            state.renders.get(),
            count,
            "unexpected renders at {phase:?}"
        );
    }

    eprintln!("Outside components");
    let () = dev_warn("Builder", "No trigger supplied. Pass a button.");
    let () = dev_warn("Builder", "No trigger supplied. Pass a button.");
}

#[test]
fn warnings_are_effect_only_mount_local_and_development_only() {
    // A fresh process lets us check real diagnostics and their order without replacing the sink.
    if env::var_os(CHILD_ENV).is_some() {
        exercise_public_apis();
        return;
    }
    let output = Command::new(env::current_exe().unwrap())
        .args([
            "--exact",
            "warnings_are_effect_only_mount_local_and_development_only",
            "--nocapture",
        ])
        .env(CHILD_ENV, "1")
        .output()
        .unwrap();
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(
        output.status.success(),
        "{}\n{stderr}",
        String::from_utf8_lossy(&output.stdout)
    );
    let mut expected = vec!["Committed Valid"];
    if cfg!(debug_assertions) {
        expected.push("DefaultField: Missing a label. Pass label.");
    }
    expected.push("Committed Conflict");
    let conflict = "Field: is_optional and is_required are mutually exclusive. Remove is_required.";
    if cfg!(debug_assertions) {
        expected.push(conflict);
    }
    expected.extend([
        "Committed ConflictAgain",
        "Committed RevisedConflict",
        "Committed Resolved",
        "Committed Conflict",
        "Committed Unmounted",
        "Committed Conflict",
    ]);
    if cfg!(debug_assertions) {
        expected.extend(["DefaultField: Missing a label. Pass label.", conflict]);
    }
    expected.push("Outside components");
    if cfg!(debug_assertions) {
        expected.extend(["Builder: No trigger supplied. Pass a button."; 2]);
    }
    assert_eq!(stderr.lines().collect::<Vec<_>>(), expected);
}
