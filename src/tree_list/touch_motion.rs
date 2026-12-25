use std::cell::RefCell;
use std::rc::{Rc, Weak};

use wasm_bindgen::{JsCast, JsValue, closure::Closure, prelude::wasm_bindgen};
use web_sys::js_sys::{Array, Object, Reflect};
use web_sys::{Element, MediaQueryList, Window};

use super::browser::{Listener, elements, has_rects, owns, top};
use crate::motion::theme_timing::{ThemeTiming, TimingFallback, read_theme_timing_tokens};
use crate::utils::shared_resize_observer::{ResizeBox, ResizeObservation};
use crate::utils::touch_queries::TOUCH_QUERY;

const EXITING: &str = "data-tree-list-exiting";
const MOVING: &str = "data-tree-list-moving";
const GROUP: &str = ":scope > .astryx-tree-list__group";

#[wasm_bindgen]
extern "C" {
    type AnimatedElement;
    #[wasm_bindgen(method, structural, catch)]
    fn animate(
        this: &AnimatedElement,
        frames: &Array,
        options: &Object,
    ) -> Result<Animation, JsValue>;

    type Animation;
    #[wasm_bindgen(method, structural)]
    fn cancel(this: &Animation);
    #[wasm_bindgen(method, structural, getter)]
    fn effect(this: &Animation) -> Option<AnimationEffect>;
    #[wasm_bindgen(method, structural, getter)]
    fn finished(this: &Animation) -> Finished;

    type AnimationEffect;
    #[wasm_bindgen(method, structural, js_name = getComputedTiming)]
    fn timing(this: &AnimationEffect) -> JsValue;

    type Finished;
    #[wasm_bindgen(method, structural, catch, js_name = then)]
    fn on_settle(this: &Finished, success: &JsValue, failure: &JsValue) -> Result<(), JsValue>;
}

#[derive(Clone, Copy)]
enum Frames {
    Travel,
    Chevron,
    FadeIn,
    FadeOut,
}

impl Frames {
    fn frame(self, value: f64) -> Object {
        let keyframe = Object::new();
        let (property, value) = match self {
            Self::Travel => {
                let _ = Reflect::set(&keyframe, &"composite".into(), &"add".into());
                ("translate", JsValue::from_str(&format!("0 {value}px")))
            }
            Self::Chevron => (
                "transform",
                JsValue::from_str(&format!("rotate({value}deg)")),
            ),
            Self::FadeIn | Self::FadeOut => ("opacity", JsValue::from_f64(value)),
        };
        let _ = Reflect::set(&keyframe, &property.into(), &value);
        keyframe
    }

    fn clear_exit(self, element: &Element) {
        if matches!(self, Self::FadeOut) {
            let _ = element.remove_attribute(EXITING);
            let _ = element.remove_attribute("inert");
        }
    }
}

struct Running {
    element: Element,
    animation: Animation,
    frames: Frames,
    from: f64,
    to: f64,
    identity: Rc<()>,
}

impl Running {
    fn value(&self) -> f64 {
        let progress = self
            .animation
            .effect()
            .and_then(|effect| Reflect::get(&effect.timing(), &"progress".into()).ok())
            .and_then(|progress| progress.as_f64())
            .unwrap_or(0.0);
        self.from + (self.to - self.from) * progress
    }

    fn cancel(self) {
        self.animation.cancel();
        self.frames.clear_exit(&self.element);
    }
}

struct RowLayout {
    row: Element,
    top: f64,
    group: Option<Element>,
    is_open: bool,
}

pub(super) struct TouchMotion {
    root: Element,
    view: Window,
    touch: Option<MediaQueryList>,
    reduced_motion: Option<MediaQueryList>,
    previous: RefCell<Vec<RowLayout>>,
    running: RefCell<Vec<Running>>,
    _resize: Option<ResizeObservation>,
    _media: Vec<Listener>,
}

impl TouchMotion {
    pub(super) fn new(root: &Element, view: &Window) -> Rc<Self> {
        let motion = Rc::new_cyclic(|weak: &Weak<Self>| {
            let touch = view.match_media(TOUCH_QUERY).ok().flatten();
            let reduced_motion = view
                .match_media("(prefers-reduced-motion: reduce)")
                .ok()
                .flatten();
            let media = touch
                .iter()
                .chain(&reduced_motion)
                .filter_map(|query| {
                    let weak = weak.clone();
                    Listener::new(query, "change", move |_| {
                        if let Some(motion) = weak.upgrade() {
                            motion.stop_all();
                            motion.refresh();
                        }
                    })
                })
                .collect();
            let owner = weak.clone();
            let resize = ResizeObservation::new(view, move |_| {
                if let Some(motion) = owner.upgrade() {
                    motion.refresh();
                }
            });
            if let Some(resize) = &resize {
                resize.observe(root, ResizeBox::Content);
            }
            Self {
                root: root.clone(),
                view: view.clone(),
                touch,
                reduced_motion,
                previous: RefCell::default(),
                running: RefCell::default(),
                _resize: resize,
                _media: media,
            }
        });
        motion.refresh();
        motion
    }

    fn current_value(&self, element: &Element, fallback: f64) -> f64 {
        self.running
            .borrow()
            .iter()
            .find(|motion| motion.element == *element)
            .map_or(fallback, Running::value)
    }

    fn measure(&self) -> Vec<RowLayout> {
        let can_animate = self.touch.as_ref().is_some_and(MediaQueryList::matches)
            && Reflect::get(self.root.as_ref(), &"animate".into())
                .is_ok_and(|animate| animate.is_function());
        if !can_animate || !has_rects(&self.root) {
            return Vec::new();
        }
        let origin = top(&self.root);
        elements(&self.root, ".astryx-tree-list__row")
            .filter_map(|row| {
                let item = row.parent_element()?;
                // An interrupted exit is still inert until the old animation is cancelled.
                if !owns(&self.root, &item)
                    || row
                        .closest("[hidden],[inert]:not([data-tree-list-exiting])")
                        .ok()
                        .flatten()
                        .is_some()
                    || !has_rects(&row)
                {
                    return None;
                }
                let group = item.query_selector(GROUP).ok().flatten();
                let is_open = group
                    .as_ref()
                    .is_some_and(|group| !group.has_attribute("hidden"));
                let top = top(&row) - origin - self.current_value(&row, 0.0);
                Some(RowLayout {
                    row,
                    top,
                    group,
                    is_open,
                })
            })
            .collect()
    }

    fn refresh(&self) {
        self.previous.replace(self.measure());
    }

    fn stop(&self, element: &Element) {
        let removed = {
            let mut running = self.running.borrow_mut();
            running
                .iter()
                .position(|motion| motion.element == *element)
                .map(|index| running.remove(index))
        };
        if let Some(motion) = removed {
            motion.cancel();
            if self.running.borrow().is_empty() {
                let _ = self.root.remove_attribute(MOVING);
            }
        }
    }

    fn stop_all(&self) {
        for motion in self.running.take() {
            motion.cancel();
        }
        let _ = self.root.remove_attribute(MOVING);
    }

    fn play(
        self: &Rc<Self>,
        element: &Element,
        frames: Frames,
        from: f64,
        to: f64,
        timing: &ThemeTiming,
    ) {
        let options = Object::new();
        for (key, value) in [
            ("duration", JsValue::from_f64(timing.duration_ms)),
            ("easing", timing.easing.as_str().into()),
            ("fill", "both".into()),
        ] {
            let _ = Reflect::set(&options, &key.into(), &value);
        }
        let keyframes = Array::of2(frames.frame(from).as_ref(), frames.frame(to).as_ref());
        let Ok(animation) = element
            .unchecked_ref::<AnimatedElement>()
            .animate(&keyframes, &options)
        else {
            frames.clear_exit(element);
            return;
        };
        let finished = animation.finished();
        let identity = Rc::new(());
        // A cancelled predecessor can settle after its replacement has started.
        let old_identity = Rc::downgrade(&identity);
        let owner = Rc::downgrade(self);
        self.running.borrow_mut().push(Running {
            element: element.clone(),
            animation,
            frames,
            from,
            to,
            identity,
        });
        let _ = self.root.set_attribute(MOVING, "");
        let settle = Closure::once_into_js(move || {
            let Some(owner) = owner.upgrade() else { return };
            let target = owner
                .running
                .borrow()
                .iter()
                .find(|motion| old_identity.ptr_eq(&Rc::downgrade(&motion.identity)))
                .map(|motion| motion.element.clone());
            if let Some(target) = target {
                owner.stop(&target);
            }
        });
        if finished.on_settle(&settle, &settle).is_err() {
            self.stop(element);
        }
    }

    fn timing(&self, should_glide: bool) -> ThemeTiming {
        if !should_glide {
            // The reduced-motion touch cross-fade never translates or rotates.
            return ThemeTiming {
                duration_ms: 200.0,
                easing: "ease-in-out".into(),
            };
        }
        let ease = self
            .view
            .get_computed_style(&self.root)
            .ok()
            .flatten()
            .and_then(|style| style.get_property_value("--ease-standard").ok())
            .unwrap_or_default();
        read_theme_timing_tokens(
            &self.root,
            "--duration-medium",
            "--ease-move",
            Some(TimingFallback {
                duration: "410ms",
                milliseconds: 0.0,
                missing_duration: None,
                easing: ease.trim(),
            }),
        )
    }

    pub(super) fn update(self: &Rc<Self>) {
        let next = self.measure();
        let before = self.previous.take();
        let changed = next
            .iter()
            .filter(|after| {
                before.iter().any(|prior| {
                    // Descendants added or removed by an outer disclosure move with its group.
                    prior.row == after.row
                        && prior.group.is_some()
                        && prior.group == after.group
                        && prior.is_open != after.is_open
                })
            })
            .collect::<Vec<_>>();
        let detached = self
            .running
            .borrow()
            .iter()
            .filter(|motion| {
                !self.root.contains(Some(&motion.element))
                    || motion.element.parent_element().is_some_and(|parent| {
                        parent.closest("[hidden],[inert]").ok().flatten().is_some()
                    })
            })
            .map(|motion| motion.element.clone())
            .collect::<Vec<_>>();
        for element in detached {
            self.stop(&element);
        }
        if !changed.is_empty() {
            let should_glide = !self
                .reduced_motion
                .as_ref()
                .is_some_and(MediaQueryList::matches);
            let timing = self.timing(should_glide);
            if timing.duration_ms > 0.0 {
                if should_glide {
                    self.glide_rows(&before, &next, &timing);
                }
                for row in changed {
                    self.animate_disclosure(row, should_glide, &timing);
                }
            }
        }
        self.previous.replace(next);
    }

    fn glide_rows(
        self: &Rc<Self>,
        before: &[RowLayout],
        after: &[RowLayout],
        timing: &ThemeTiming,
    ) {
        for RowLayout { row, top, .. } in after {
            let Some(prior) = before
                .iter()
                .find(|prior| prior.row == *row && prior.top != *top)
            else {
                continue;
            };
            let delta = prior.top + self.current_value(row, 0.0) - top;
            self.stop(row);
            if delta != 0.0 {
                self.play(row, Frames::Travel, delta, 0.0, timing);
            }
        }
    }

    fn animate_disclosure(
        self: &Rc<Self>,
        layout: &RowLayout,
        should_glide: bool,
        timing: &ThemeTiming,
    ) {
        let Some(group) = &layout.group else { return };
        if should_glide
            && let Ok(Some(chevron)) = layout
                .row
                .query_selector(":scope > .astryx-tree-list__marker > svg")
        {
            let angle = self.current_value(&chevron, if layout.is_open { 0.0 } else { 90.0 });
            self.stop(&chevron);
            self.play(
                &chevron,
                Frames::Chevron,
                angle,
                if layout.is_open { 90.0 } else { 0.0 },
                timing,
            );
        }
        let opacity = self.current_value(group, if layout.is_open { 0.0 } else { 1.0 });
        self.stop(group);
        if layout.is_open {
            self.play(group, Frames::FadeIn, opacity, 1.0, timing);
        } else {
            // The exit keeps paint, not layout or focusability.
            let _ = group.set_attribute("inert", "");
            let _ = group.set_attribute(EXITING, "");
            self.play(group, Frames::FadeOut, opacity, 0.0, timing);
        }
    }
}

impl Drop for TouchMotion {
    fn drop(&mut self) {
        self.stop_all();
    }
}
