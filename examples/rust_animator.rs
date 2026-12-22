//! Public Rust animator fixture: application-owned nodes and explicit component cleanup.
use dioxus::prelude::*;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::JsCast;

use astryx_dioxus::{
    AnimatorChannel, AnimatorError, AnimatorHandle, AnimatorOptions, AnimatorSnapshot,
    AnimatorValues, create_animator,
};

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let mut is_mounted = use_signal(|| true);
    rsx! {
        style { "
            html, body {{ margin:0; background:white; color:black; font:14px sans-serif; }}
            #rust-toolbar {{ display:flex; flex-wrap:wrap; gap:4px; max-width:780px; }}
            #rust-toolbar button, #rust-toggle-panel {{ min-height:28px; }}
            #rust-a, #rust-b {{ position:absolute; left:0; top:300px; width:48px;
                height:64px; background:#3366cc; border-radius:6px; }}
            #rust-b {{ top:420px; }}
            output {{ display:block; }}
        " }
        button { id: "rust-toggle-panel", onclick: move |_| is_mounted.toggle(), "Toggle panel" }
        if is_mounted() { Panel {} }
    }
}

#[derive(Clone, Copy)]
enum Action {
    AttachA,
    AttachB,
    Detach,
    Set,
    SetX,
    CloneSet,
    SetInvalid,
    Reset,
    Snapshot,
    Animate,
    AnimateMulti,
    AnimateVelocity,
    Decay,
    Stop,
    Destroy,
    DropFuture,
    Peer,
}

impl Action {
    fn controls() -> [(Self, &'static str); 17] {
        [
            (Self::AttachA, "attach-a"),
            (Self::AttachB, "attach-b"),
            (Self::Detach, "detach"),
            (Self::Set, "set"),
            (Self::SetX, "set-x"),
            (Self::CloneSet, "clone-set"),
            (Self::SetInvalid, "set-invalid"),
            (Self::Reset, "reset"),
            (Self::Snapshot, "snapshot"),
            (Self::Animate, "animate"),
            (Self::AnimateMulti, "animate-multi"),
            (Self::AnimateVelocity, "animate-velocity"),
            (Self::Decay, "decay"),
            (Self::Stop, "stop"),
            (Self::Destroy, "destroy"),
            (Self::DropFuture, "drop-future"),
            (Self::Peer, "peer"),
        ]
    }
}

fn snapshot_text(value: AnimatorSnapshot) -> String {
    format!(
        "{},{},{},{},{}",
        value.x, value.y, value.scale, value.rotate, value.opacity
    )
}

fn rest_values() -> AnimatorValues {
    AnimatorValues {
        x: Some(0.0),
        y: Some(0.0),
        scale: Some(1.0),
        rotate: Some(0.0),
        opacity: Some(1.0),
    }
}

#[cfg(target_arch = "wasm32")]
fn attach_node(handle: &AnimatorHandle, id: &str) -> Result<(), String> {
    let element = web_sys::window()
        .and_then(|window| window.document())
        .and_then(|document| document.get_element_by_id(id))
        .ok_or_else(|| "Caller could not find attachment node".to_string())?
        .dyn_into::<web_sys::HtmlElement>()
        .map_err(|_| "Caller attachment node is not HTML".to_string())?;
    handle.attach(Some(&element)).map_err(|err| err.to_string())
}

#[cfg(not(target_arch = "wasm32"))]
fn attach_node(_handle: &AnimatorHandle, _id: &str) -> Result<(), String> {
    Err("DOM attachment is available only in a browser".to_string())
}

fn operate(action: Action, primary: &AnimatorHandle, peer: &AnimatorHandle) -> Result<(), String> {
    let result: Result<(), AnimatorError> = match action {
        Action::AttachA => return attach_node(primary, "rust-a"),
        Action::AttachB => {
            peer.detach().map_err(|err| err.to_string())?;
            return attach_node(primary, "rust-b");
        }
        Action::Detach => primary.detach(),
        Action::Set => primary.set(AnimatorValues {
            x: Some(40.0),
            y: Some(8.0),
            scale: Some(0.5),
            rotate: Some(90.0),
            opacity: Some(0.3),
        }),
        Action::SetX => primary.set(AnimatorValues::default().with(AnimatorChannel::X, 80.0)),
        Action::CloneSet => primary
            .clone()
            .set(AnimatorValues::default().with(AnimatorChannel::X, 60.0)),
        Action::SetInvalid => primary.set(AnimatorValues {
            x: Some(f64::NAN),
            y: Some(f64::INFINITY),
            scale: Some(f64::NEG_INFINITY),
            rotate: Some(f64::NAN),
            opacity: Some(f64::INFINITY),
        }),
        Action::Reset => primary.set(rest_values()),
        Action::Stop => primary.stop(),
        Action::Destroy => primary.destroy(),
        Action::DropFuture => {
            drop(primary.animate(
                AnimatorValues::default().with(AnimatorChannel::X, 300.0),
                AnimatorOptions::default(),
            ));
            Ok(())
        }
        Action::Peer => {
            // Caller policy: never attach two live animators to the same node.
            attach_node(primary, "rust-a")?;
            attach_node(peer, "rust-b")?;
            peer.set(AnimatorValues {
                x: Some(30.0),
                opacity: Some(0.8),
                ..AnimatorValues::default()
            })
        }
        _ => Ok(()),
    };
    result.map_err(|err| err.to_string())
}

#[component]
fn Panel() -> Element {
    let handles = use_hook(|| {
        create_animator().and_then(|primary| match create_animator() {
            Ok(peer) => Ok((primary, peer)),
            Err(err) => {
                let _ = primary.destroy();
                Err(err)
            }
        })
    });
    let cleanup = handles.clone();
    // The factory is caller-owned, including when a pending future outlives a clone.
    use_drop(move || {
        if let Ok((primary, peer)) = cleanup {
            let _ = primary.destroy();
            let _ = peer.destroy();
        }
    });
    let mut status = use_signal(|| "ready".to_string());
    let mut values = use_signal(|| snapshot_text(AnimatorSnapshot::default()));
    let mut velocities = use_signal(|| "0,0,0,0,0".to_string());
    let mut settlement = use_signal(|| "none".to_string());
    let mut arrivals = use_signal(|| 0_u32);
    let (primary, peer) = match handles {
        Ok(handles) => handles,
        Err(err) => return rsx! { output { id: "rust-ready", "{err}" } },
    };
    let dispatch = move |(action, name): (Action, &'static str)| {
        status.set(name.to_string());
        let target = AnimatorValues::default().with(AnimatorChannel::X, 300.0);
        let future = match action {
            Action::Animate => Some(primary.animate(target, AnimatorOptions::default())),
            Action::AnimateMulti => Some(primary.animate(
                target.with(AnimatorChannel::Rotate, 90.0),
                AnimatorOptions::default(),
            )),
            Action::AnimateVelocity => Some(primary.animate(
                AnimatorValues::default().with(AnimatorChannel::X, 120.0),
                AnimatorOptions {
                    velocity: AnimatorValues::default().with(AnimatorChannel::X, 900.0),
                },
            )),
            Action::Decay => {
                Some(primary.decay(AnimatorValues::default().with(AnimatorChannel::X, 1200.0)))
            }
            _ => None,
        };
        if let Some(future) = future {
            settlement.set(format!("pending:{name}"));
            spawn(async move {
                match future.await {
                    Ok(()) => {
                        settlement.set(format!("ok:{name}"));
                        arrivals += 1;
                    }
                    Err(err) => settlement.set(format!("error:{err}")),
                }
            });
        } else if let Err(err) = operate(action, &primary, &peer) {
            status.set(format!("error:{err}"));
        }
        match (primary.get(), primary.get_velocity()) {
            (Ok(value), Ok(velocity)) => {
                values.set(snapshot_text(value));
                velocities.set(snapshot_text(velocity));
            }
            _ => status.set("error:could not read animator".to_string()),
        }
    };
    rsx! {
        output { id: "rust-ready", "true" }
        div { id: "rust-toolbar",
            for (action, name) in Action::controls() {
                button {
                    id: "rust-{name}", r#type: "button",
                    onclick: { let mut dispatch = dispatch.clone(); move |_| dispatch((action, name)) },
                    "{name}"
                }
            }
        }
        output { id: "rust-status", "{status}" }
        output { id: "rust-values", "{values}" }
        output { id: "rust-velocities", "{velocities}" }
        output { id: "rust-settlement", "{settlement}" }
        output { id: "rust-arrivals", "{arrivals}" }
        div { id: "rust-a" }
        div { id: "rust-b" }
    }
}
