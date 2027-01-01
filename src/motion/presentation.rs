//! Owns the browser animation effects and inline writes for an attached element.

use std::cell::RefCell;
use std::rc::{Rc, Weak};

use wasm_bindgen::{JsCast, JsValue, closure::Closure};
use web_sys::js_sys::{Array, Function, Number, Object, Reflect};
use web_sys::{CssStyleDeclaration, HtmlElement, Window};

use self::offsets::{
    PresentedOffset, clear_presented_resolve, register_presented_offset, write_presented_resolve,
};
use super::animator::{Model, PROPERTY_COUNT, PartialValues, Property, Track};

#[cfg(feature = "motion-internals")]
pub mod custom;
pub mod offsets;
mod reuse;

#[cfg(feature = "motion-internals")]
use self::custom::CustomChannel;
use self::reuse::{baked_frames, remember_frames, shared_sample_times, task_bake_key};

pub const END_HOLD_MS: f64 = 60_000.0;
const END_HOLD_SECONDS: f64 = END_HOLD_MS / 1000.0;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum RenderPhase {
    Rebuild,
    Retirement,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaintChannel {
    Translate,
    Scale,
    Rotate,
    Opacity,
}

impl PaintChannel {
    pub const ALL: [Self; 4] = [Self::Translate, Self::Rotate, Self::Scale, Self::Opacity];

    pub fn for_property(property: Property) -> Self {
        match property {
            Property::X | Property::Y => Self::Translate,
            Property::ScaleX | Property::ScaleY => Self::Scale,
            Property::Rotate => Self::Rotate,
            Property::Opacity => Self::Opacity,
        }
    }

    pub fn flag(self) -> u8 {
        1 << self as u8
    }

    fn name(self) -> &'static str {
        match self {
            Self::Translate => "translate",
            Self::Scale => "scale",
            Self::Rotate => "rotate",
            Self::Opacity => "opacity",
        }
    }

    fn properties(self) -> &'static [Property] {
        match self {
            Self::Translate => &[Property::X, Property::Y],
            Self::Scale => &[Property::ScaleX, Property::ScaleY],
            Self::Rotate => &[Property::Rotate],
            Self::Opacity => &[Property::Opacity],
        }
    }

    fn identity(self) -> &'static str {
        if matches!(self, Self::Opacity) {
            "1"
        } else {
            "none"
        }
    }

    fn shows_identity(self, value: &str) -> bool {
        is_identity_text(self.name(), value)
    }

    fn text(self, model: &Model, time: f64, is_inline: bool) -> String {
        let value = |property| model.presented_value(property, time);
        match self {
            Self::Translate => {
                let x = rounded(value(Property::X), 1000.0);
                let y = rounded(value(Property::Y), 1000.0);
                if is_inline && x == 0.0 && y == 0.0 {
                    "none".into()
                } else {
                    if y == 0.0 {
                        format!("{x}px")
                    } else {
                        format!("{x}px {y}px")
                    }
                }
            }
            Self::Scale => {
                let x = rounded(value(Property::ScaleX), 100_000.0);
                let y = rounded(value(Property::ScaleY), 100_000.0);
                if is_inline && x == 1.0 && y == 1.0 {
                    "none".into()
                } else if x == y {
                    x.to_string()
                } else {
                    format!("{x} {y}")
                }
            }
            Self::Rotate => {
                let rotate = rounded(value(Property::Rotate), 10_000.0);
                if is_inline && rotate == 0.0 {
                    "none".into()
                } else {
                    format!("{rotate}deg")
                }
            }
            Self::Opacity => {
                rounded(value(Property::Opacity).clamp(0.0, 1.0), 10_000.0).to_string()
            }
        }
    }
}

pub fn is_identity_text(channel: &str, value: &str) -> bool {
    let value = value.trim();
    if matches!(value, "" | "none") {
        return true;
    }
    let identity = if matches!(channel, "scale" | "opacity") {
        1.0
    } else {
        0.0
    };
    value
        .split_whitespace()
        .all(|part| (Number::parse_float(part) - identity).abs() < 1e-6)
}

fn rounded(value: f64, factor: f64) -> f64 {
    let result = (value * factor).round() / factor;
    if result == 0.0 { 0.0 } else { result }
}

pub struct Paint {
    element: HtmlElement,
    pseudo: Option<String>,
    base: PartialValues,
    #[cfg(feature = "motion-internals")]
    custom: Option<Rc<CustomChannel>>,
    effects: [Option<Effect>; 4],
    promotion: Option<PromotionLease>,
    opacity_baseline: Option<(String, String)>,
    presented: Option<PresentedOffset>,
    translation: Rc<RefCell<TranslationPresentation>>,
}

#[derive(Default)]
struct TranslationPresentation {
    tracks: [Option<Track>; 2],
    inline: [f64; 2],
    effect: Option<JsValue>,
    baked_at: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EffectPlayState {
    Idle,
    Running,
    Paused,
    Finished,
}

/// Read-only native animation clock; start and current times are seconds.
#[derive(Clone, Copy, Debug)]
pub struct EffectClock {
    pub state: Option<EffectPlayState>,
    pub start: Option<f64>,
    pub current: Option<f64>,
    pub is_pending: bool,
}

struct Effect {
    native: JsValue,
    span: f64,
    baked_at: f64,
    clocks: [Option<(u64, f64)>; PROPERTY_COUNT],
}

impl Effect {
    fn cancel(self) -> Result<(), JsValue> {
        method(&self.native, "cancel")?
            .call0(&self.native)
            .map(|_| ())
    }
}

impl Paint {
    pub fn new(element: HtmlElement, pseudo: Option<String>, base: PartialValues) -> Self {
        Self {
            element,
            pseudo,
            base,
            #[cfg(feature = "motion-internals")]
            custom: None,
            effects: [None, None, None, None],
            promotion: None,
            opacity_baseline: None,
            presented: None,
            translation: Rc::default(),
        }
    }

    #[cfg(feature = "motion-internals")]
    pub fn with_custom(mut self, custom: Option<Rc<CustomChannel>>) -> Self {
        self.custom = custom;
        self
    }

    pub fn element(&self) -> &HtmlElement {
        &self.element
    }

    pub fn can_animate(&self) -> bool {
        method(&self.element, "animate").is_ok()
    }

    pub fn inline_identities(&self) -> Result<u8, JsValue> {
        if self.pseudo.is_some() {
            return Ok(0);
        }
        let style = self.element.style();
        PaintChannel::ALL.into_iter().try_fold(0, |mask, channel| {
            #[cfg(feature = "motion-internals")]
            if self.custom_for(channel).is_some() {
                return Ok(mask);
            }
            let value = style.get_property_value(channel.name())?;
            Ok(if value == channel.identity() {
                mask | channel.flag()
            } else {
                mask
            })
        })
    }

    pub fn window(&self) -> Option<Window> {
        self.element.owner_document()?.default_view()
    }

    pub fn element_style(&self) -> Option<CssStyleDeclaration> {
        self.window()?
            .get_computed_style(&self.element)
            .ok()
            .flatten()
    }

    pub fn computed(&self) -> Option<CssStyleDeclaration> {
        let view = self.window()?;
        if let Some(pseudo) = &self.pseudo {
            view.get_computed_style_with_pseudo_elt(&self.element, pseudo)
                .ok()
                .flatten()
        } else {
            view.get_computed_style(&self.element).ok().flatten()
        }
    }

    pub fn writes_own_opacity(&self) -> bool {
        self.pseudo.is_none()
            && self.opacity_baseline.is_none()
            && self
                .element
                .style()
                .get_property_value("opacity")
                .is_ok_and(|value| !value.is_empty())
    }

    pub fn own_opacity(&self) -> f64 {
        self.computed()
            .and_then(|style| style.get_property_value("opacity").ok())
            .and_then(|text| text.parse().ok())
            .unwrap_or(1.0)
    }

    pub fn borrow_opacity(&mut self) {
        if self.pseudo.is_some() {
            return;
        }
        let style = self.element.style();
        self.opacity_baseline.get_or_insert_with(|| {
            (
                style.get_property_value("opacity").unwrap_or_default(),
                style.get_property_priority("opacity"),
            )
        });
    }

    pub fn release_opacity(&mut self) -> Result<(), JsValue> {
        if self.pseudo.is_some()
            && let Some(effect) = self.effects[PaintChannel::Opacity as usize].take()
        {
            effect.cancel()?;
        }
        if let Some((value, priority)) = self.opacity_baseline.take() {
            restore(&self.element.style(), "opacity", &value, &priority)?;
        }
        Ok(())
    }

    pub fn claim_opacity(&mut self) {
        self.opacity_baseline = None;
    }

    pub fn promote(&mut self, mask: u8) -> Result<(), JsValue> {
        #[cfg(feature = "motion-internals")]
        let mask = if self.custom.is_some() {
            mask & !PaintChannel::Translate.flag()
        } else {
            mask
        };
        if mask == 0 {
            return Ok(());
        }
        if let Some(name) = self.pseudo_promotion_property() {
            let names = PaintChannel::ALL
                .into_iter()
                .filter(|channel| mask & channel.flag() != 0)
                .map(PaintChannel::name)
                .collect::<Vec<_>>()
                .join(", ");
            return self.element.style().set_property(&name, &names);
        }
        if self.promotion.is_none() {
            self.promotion = Some(PromotionLease::acquire(
                &self.element,
                self.computed().as_ref(),
            )?);
        }
        if let Some(lease) = &self.promotion {
            lease.update(mask)?;
        }
        Ok(())
    }

    fn pseudo_promotion_property(&self) -> Option<String> {
        self.pseudo.as_ref().map(|pseudo| {
            format!(
                "--astryx-motion-will-change-{}",
                pseudo.trim_start_matches(':')
            )
        })
    }

    pub fn demote(&mut self) -> Result<(), JsValue> {
        if let Some(name) = self.pseudo_promotion_property() {
            return self.element.style().remove_property(&name).map(|_| ());
        }
        self.promotion
            .take()
            .map_or(Ok(()), |lease| lease.release())
    }

    pub fn effect_clock(&self, channel: PaintChannel) -> Option<EffectClock> {
        let native = &self.effects[channel as usize].as_ref()?.native;
        let state = match play_state(native).as_deref() {
            Some("idle") => Some(EffectPlayState::Idle),
            Some("running") => Some(EffectPlayState::Running),
            Some("paused") => Some(EffectPlayState::Paused),
            Some("finished") => Some(EffectPlayState::Finished),
            _ => None,
        };
        Some(EffectClock {
            state,
            start: animation_time(native, "startTime"),
            current: animation_time(native, "currentTime"),
            is_pending: Reflect::get(native, &"pending".into())
                .ok()
                .and_then(|value| value.as_bool())
                .unwrap_or(false),
        })
    }

    /// Map a paused native sample back into the track's current analytic clock.
    /// A resolved start can date the model after the keyframes were baked.
    pub fn paused_sample_time(&self, property: Property, track: &Track) -> Option<f64> {
        let channel = PaintChannel::for_property(property);
        let effect = self.effects[channel as usize].as_ref()?;
        let (owner, origin) = effect.clocks[property.index()]?;
        if owner != track.clock_owner {
            return None;
        }
        let clock = self.effect_clock(channel)?;
        if clock.state != Some(EffectPlayState::Paused) {
            return None;
        }
        let current = clock.current.filter(|current| current.is_finite())?;
        Some(effect.baked_at + track.origin() - origin + current)
    }

    pub fn set_effect_start(&self, channel: PaintChannel, time: f64) -> Result<(), JsValue> {
        let effect = self.effects[channel as usize].as_ref().ok_or_else(|| {
            JsValue::from_str("Cannot set start time: channel has no native effect")
        })?;
        if !time.is_finite() {
            return Err(JsValue::from_str("Animation start time must be finite"));
        }
        field(
            &Object::from(effect.native.clone()),
            "startTime",
            &(time * 1000.0).into(),
        )
    }

    pub fn start_time(&self, mask: u8) -> Option<f64> {
        PaintChannel::ALL
            .into_iter()
            .filter(|channel| mask & channel.flag() != 0)
            .filter_map(|channel| self.effects[channel as usize].as_ref())
            .filter_map(|effect| {
                Reflect::get(&effect.native, &JsValue::from_str("startTime"))
                    .ok()?
                    .as_f64()
            })
            .reduce(f64::min)
            .map(|ms| ms / 1000.0)
    }

    pub fn start_pending_on_frame(&self, mask: u8, time: f64) -> Result<(), JsValue> {
        for native in PaintChannel::ALL
            .into_iter()
            .filter(|channel| mask & channel.flag() != 0)
            .filter_map(|channel| {
                self.effects[channel as usize]
                    .as_ref()
                    .map(|effect| &effect.native)
            })
        {
            if animation_time(native, "startTime").is_none()
                && play_state(native).as_deref() == Some("running")
            {
                Reflect::set(
                    native,
                    &JsValue::from_str("startTime"),
                    &(time * 1000.0).into(),
                )?;
            }
        }
        Ok(())
    }

    pub fn finished_before_start(&self, mask: u8) -> bool {
        let states: Vec<_> = PaintChannel::ALL
            .into_iter()
            .filter(|channel| mask & channel.flag() != 0)
            .filter_map(|channel| self.effects[channel as usize].as_ref())
            .filter_map(|effect| play_state(&effect.native))
            .collect();
        states.iter().any(|state| state == "finished")
            && states
                .iter()
                .all(|state| matches!(state.as_str(), "finished" | "idle"))
    }

    pub fn is_finished(&self, property: Property) -> bool {
        self.effects[PaintChannel::for_property(property) as usize]
            .as_ref()
            .is_some_and(|effect| play_state(&effect.native).as_deref() == Some("finished"))
    }

    pub fn remaining(&self, property: Property, now: f64, uses_wall_time: bool) -> f64 {
        let channel = PaintChannel::for_property(property);
        self.effects[channel as usize]
            .as_ref()
            .map(|effect| {
                let elapsed = match play_state(&effect.native).as_deref() {
                    Some("finished") => return 0.0,
                    Some("running") => {
                        let start = animation_time(&effect.native, "startTime");
                        let current = animation_time(&effect.native, "currentTime");
                        if uses_wall_time || current.is_none() {
                            let Some(start) = start else {
                                return effect.span.max(1.0 / 60.0);
                            };
                            now - start
                        } else {
                            current.unwrap_or_default()
                        }
                    }
                    _ => animation_time(&effect.native, "currentTime").unwrap_or_default(),
                };
                (effect.span - elapsed).max(0.0)
            })
            .unwrap_or(0.0)
    }

    pub fn render(
        &mut self,
        model: &Model,
        mask: u8,
        time: f64,
        is_browser_start: bool,
    ) -> Result<(), JsValue> {
        let releases = self.render_deferred(model, mask, time, is_browser_start)?;
        self.release_identities(&releases)
    }

    pub(crate) fn render_deferred(
        &mut self,
        model: &Model,
        mask: u8,
        time: f64,
        is_browser_start: bool,
    ) -> Result<Vec<PaintChannel>, JsValue> {
        self.render_phase(model, mask, time, is_browser_start, RenderPhase::Rebuild)
    }

    pub(crate) fn retire(
        &mut self,
        model: &Model,
        mask: u8,
        time: f64,
        is_browser_start: bool,
    ) -> Result<(), JsValue> {
        let releases =
            self.render_phase(model, mask, time, is_browser_start, RenderPhase::Retirement)?;
        self.release_identities(&releases)
    }

    fn render_phase(
        &mut self,
        model: &Model,
        mask: u8,
        time: f64,
        is_browser_start: bool,
        phase: RenderPhase,
    ) -> Result<Vec<PaintChannel>, JsValue> {
        let dpr = self
            .window()
            .map_or(1.0, |view| view.device_pixel_ratio().max(1.0));
        let can_animate = self.can_animate();
        let mut releases = Vec::new();
        for channel in PaintChannel::ALL
            .into_iter()
            .filter(|channel| mask & channel.flag() != 0)
        {
            let mut end = time;
            for property in channel.properties() {
                if let Some(track) = model.tracks[property.index()]
                    .as_ref()
                    .filter(|track| !track.is_jump())
                {
                    end = end.max(track.end());
                }
            }
            // Rebuilds cancel ordinary effects before writing their start pose.
            // Retirement writes the final inline pose before cancellation, so
            // the compositor hands off to the endpoint rather than the start.
            // A returning dip starts a new curve and follows the rebuild path.
            if self.pseudo.is_none()
                && (phase == RenderPhase::Rebuild || end > time)
                && let Some(previous) = self.effects[channel as usize].take()
            {
                previous.cancel()?;
            }
            #[cfg(feature = "motion-internals")]
            let custom = self.custom_for(channel);
            if self.pseudo.is_none() {
                let time = if can_animate { time } else { end };
                self.write_inline(model, channel, time, end, &mut releases)?;
            }
            let needs_hold = self.pseudo.is_some()
                && channel.properties().iter().any(|property| {
                    let i = property.index();
                    let Some(base) = self.base[i] else {
                        return true;
                    };
                    (model.presented_value(*property, time) - base).abs() > property.tolerance()
                });
            let next = if can_animate && (end > time || needs_hold) {
                Some(Effect {
                    native: animate(
                        BakeTarget {
                            element: &self.element,
                            pseudo: self.pseudo.as_deref(),
                            #[cfg(feature = "motion-internals")]
                            custom,
                        },
                        channel,
                        model,
                        time,
                        end,
                        dpr,
                        is_browser_start && end > time,
                    )?,
                    span: end - time,
                    baked_at: time,
                    clocks: Property::ALL.map(|property| {
                        model.tracks[property.index()]
                            .as_ref()
                            .map(|track| (track.clock_owner, track.origin()))
                    }),
                })
            } else {
                None
            };
            if let Some(old) = std::mem::replace(&mut self.effects[channel as usize], next) {
                old.cancel()?;
            }
        }
        if mask & PaintChannel::Translate.flag() != 0 {
            self.update_presented(model, time);
        }
        Ok(releases)
    }

    fn write_inline(
        &self,
        model: &Model,
        channel: PaintChannel,
        time: f64,
        end: f64,
        releases: &mut Vec<PaintChannel>,
    ) -> Result<(), JsValue> {
        let style = self.element.style();
        #[cfg(feature = "motion-internals")]
        if let Some(custom) = self.custom_for(channel) {
            let x = model.presented_value(Property::X, time);
            style.set_property(&custom.property.name, &custom.property.text(x))?;
            if let Some(companion) = &custom.companion {
                style.set_property(
                    &companion.property.name,
                    &companion.property.text((companion.map)(x)),
                )?;
            }
            return Ok(());
        }
        let text = channel.text(model, time, true);
        if style.get_property_value(channel.name())? != text {
            style.set_property(channel.name(), &text)?;
        }
        if end == time && text == channel.identity() {
            releases.push(channel);
        }
        Ok(())
    }

    #[cfg(feature = "motion-internals")]
    fn custom_for(&self, channel: PaintChannel) -> Option<&CustomChannel> {
        matches!(channel, PaintChannel::Translate)
            .then(|| self.custom.as_deref())
            .flatten()
    }

    fn update_presented(&mut self, model: &Model, time: f64) {
        if self.pseudo.is_some() {
            return;
        }
        #[cfg(feature = "motion-internals")]
        if self.custom.is_some() {
            return;
        }
        let effect = self.effects[PaintChannel::Translate as usize]
            .as_ref()
            .map(|effect| effect.native.clone());
        if effect.is_none() {
            if self.presented.take().is_some() {
                clear_presented_resolve(&self.element);
            }
            *self.translation.borrow_mut() = TranslationPresentation::default();
            return;
        }
        let style = self
            .element
            .style()
            .get_property_value("translate")
            .unwrap_or_default();
        let mut parts = style.split_ascii_whitespace().map(|value| {
            value
                .trim_end_matches("px")
                .parse::<f64>()
                .unwrap_or_default()
        });
        let inline = [
            parts.next().unwrap_or_default(),
            parts.next().unwrap_or_default(),
        ];
        let tracks =
            [Property::X, Property::Y].map(|property| model.tracks[property.index()].clone());
        *self.translation.borrow_mut() = TranslationPresentation {
            tracks,
            inline,
            effect,
            baked_at: time,
        };
        if self.presented.is_none() {
            let translation = self.translation.clone();
            let element = self.element.clone();
            let reader = move |at: JsValue| {
                let translation = translation.borrow();
                let elapsed = |key: &str| {
                    translation.effect.as_ref().and_then(|native| {
                        Reflect::get(native, &key.into())
                            .ok()?
                            .as_f64()
                            .map(|ms| ms / 1000.0)
                    })
                };
                let at = at
                    .as_f64()
                    .and_then(|time| Some(time / 1000.0 - elapsed("startTime")?))
                    .or_else(|| elapsed("currentTime"))
                    .unwrap_or_default();
                let parts = Array::new();
                for (track, inline) in translation.tracks.iter().zip(translation.inline) {
                    let value = track.as_ref().map_or(inline, |track| {
                        track.sample(translation.baked_at + at, false).0
                    });
                    parts.push(&(value - inline).into());
                }
                parts
            };
            self.presented = Some(register_presented_offset(
                self.element.clone().into(),
                reader,
                move || write_presented_resolve(&element),
            ));
        }
    }

    pub(crate) fn release_identities(&self, channels: &[PaintChannel]) -> Result<(), JsValue> {
        if channels.is_empty() {
            return Ok(());
        }
        let style = self.element.style();
        let mut priorities = Vec::with_capacity(channels.len());
        for channel in channels {
            priorities.push(style.get_property_priority(channel.name()));
            style.remove_property(channel.name())?;
        }
        if let Some(computed) = self.computed() {
            let held = channels
                .iter()
                .map(|channel| {
                    computed
                        .get_property_value(channel.name())
                        .map(|value| !channel.shows_identity(&value))
                })
                .collect::<Result<Vec<_>, _>>()?;
            for ((channel, priority), should_restore) in channels.iter().zip(priorities).zip(held) {
                if should_restore {
                    style.set_property_with_priority(
                        channel.name(),
                        channel.identity(),
                        &priority,
                    )?;
                }
            }
        }
        Ok(())
    }
}

impl Drop for Paint {
    fn drop(&mut self) {
        if self.presented.take().is_some() {
            clear_presented_resolve(&self.element);
        }
        for effect in self.effects.iter_mut().filter_map(Option::take) {
            let _ = effect.cancel();
        }
        let _ = self.release_opacity();
        let _ = self.demote();
    }
}

thread_local! {
    static PROMOTIONS: RefCell<Vec<Weak<RefCell<Promotion>>>> = const { RefCell::new(Vec::new()) };
}

struct Promotion {
    element: HtmlElement,
    inline: String,
    priority: String,
    base: String,
    written: Option<String>,
    owners: Vec<(Rc<()>, u8)>,
    order: Vec<PaintChannel>,
}

struct PromotionLease {
    shared: Rc<RefCell<Promotion>>,
    owner: Rc<()>,
}

impl PromotionLease {
    fn acquire(
        element: &HtmlElement,
        computed: Option<&CssStyleDeclaration>,
    ) -> Result<Self, JsValue> {
        let shared = PROMOTIONS.with_borrow_mut(|promotions| {
            promotions.retain(|lease| lease.strong_count() != 0);
            if let Some(shared) = promotions
                .iter()
                .filter_map(Weak::upgrade)
                .find(|entry| &entry.borrow().element == element)
            {
                return Ok::<_, JsValue>(shared);
            }
            let style = element.style();
            let inline = style.get_property_value("will-change")?;
            let base = if inline.is_empty() {
                computed
                    .map(|style| style.get_property_value("will-change"))
                    .transpose()?
                    .unwrap_or_default()
            } else {
                inline.clone()
            };
            let shared = Rc::new(RefCell::new(Promotion {
                element: element.clone(),
                inline,
                priority: style.get_property_priority("will-change"),
                base,
                written: None,
                owners: Vec::new(),
                order: Vec::new(),
            }));
            promotions.push(Rc::downgrade(&shared));
            Ok(shared)
        })?;
        let owner = Rc::new(());
        shared.borrow_mut().owners.push((owner.clone(), 0));
        Ok(Self { shared, owner })
    }

    fn update(&self, mask: u8) -> Result<(), JsValue> {
        let mut shared = self.shared.borrow_mut();
        if let Some((_, channels)) = shared
            .owners
            .iter_mut()
            .find(|(owner, _)| Rc::ptr_eq(owner, &self.owner))
        {
            *channels = mask;
        }
        shared.apply()
    }

    fn release(self) -> Result<(), JsValue> {
        let mut shared = self.shared.borrow_mut();
        shared
            .owners
            .retain(|(owner, _)| !Rc::ptr_eq(owner, &self.owner));
        shared.apply()
    }
}

impl Promotion {
    fn apply(&mut self) -> Result<(), JsValue> {
        const NAME: &str = "will-change";
        let style = self.element.style();
        let current = style.get_property_value(NAME)?;
        if self
            .written
            .as_ref()
            .is_some_and(|written| *written != current)
        {
            // A caller replaced our inline declaration while the lease was live.
            self.written = None;
            self.priority = style.get_property_priority(NAME);
            self.inline = current.clone();
            self.base = current.clone();
        }
        let mask = self.owners.iter().fold(0, |mask, (_, flags)| mask | flags);
        self.order.retain(|channel| mask & channel.flag() != 0);
        for channel in PaintChannel::ALL {
            if mask & channel.flag() != 0 && !self.order.contains(&channel) {
                self.order.push(channel);
            }
        }
        if mask == 0 {
            if self.written.take().is_some() {
                restore(&style, NAME, &self.inline, &self.priority)?;
            }
            return Ok(());
        }
        let mut parts: Vec<_> = self
            .base
            .split(',')
            .map(str::trim)
            .filter(|part| !part.is_empty() && *part != "auto")
            .collect();
        for channel in &self.order {
            let name = channel.name();
            if !parts.contains(&name) {
                parts.push(name);
            }
        }
        let joined = parts.join(", ");
        if joined != current {
            style.set_property_with_priority(NAME, &joined, &self.priority)?;
            self.written = Some(joined);
        }
        Ok(())
    }
}

fn restore(
    style: &CssStyleDeclaration,
    name: &str,
    value: &str,
    priority: &str,
) -> Result<(), JsValue> {
    if value.is_empty() {
        style.remove_property(name).map(|_| ())
    } else {
        style.set_property_with_priority(name, value, priority)
    }
}

fn animation_time(animation: &JsValue, key: &str) -> Option<f64> {
    Reflect::get(animation, &key.into())
        .ok()?
        .as_f64()
        .map(|ms| ms / 1000.0)
}

fn play_state(animation: &JsValue) -> Option<String> {
    Reflect::get(animation, &"playState".into())
        .ok()?
        .as_string()
}

pub fn method(value: &JsValue, name: &str) -> Result<Function, JsValue> {
    Reflect::get(value, &JsValue::from_str(name))?.dyn_into()
}

pub fn now(view: Option<&Window>) -> f64 {
    let global = web_sys::js_sys::global();
    let realm = view.map_or(global.as_ref(), AsRef::as_ref);
    Reflect::get(realm, &JsValue::from_str("performance"))
        .and_then(|performance| method(&performance, "now")?.call0(&performance))
        .ok()
        .and_then(|value| value.as_f64())
        .unwrap_or_else(web_sys::js_sys::Date::now)
        / 1000.0
}

fn field(object: &Object, name: &str, value: &JsValue) -> Result<(), JsValue> {
    Reflect::set(object, &JsValue::from_str(name), value).and_then(|ok| {
        if ok {
            Ok(())
        } else {
            Err(JsValue::from_str("Could not set animation field"))
        }
    })
}

struct BakeTarget<'a> {
    element: &'a HtmlElement,
    pseudo: Option<&'a str>,
    #[cfg(feature = "motion-internals")]
    custom: Option<&'a CustomChannel>,
}

fn animate(
    target: BakeTarget<'_>,
    channel: PaintChannel,
    model: &Model,
    start: f64,
    end: f64,
    dpr: f64,
    is_browser_start: bool,
) -> Result<JsValue, JsValue> {
    let can_cache = target.pseudo.is_none();
    #[cfg(feature = "motion-internals")]
    let can_cache = can_cache && target.custom.is_none();
    let key = if can_cache {
        task_bake_key(channel, model, start, end, dpr)
    } else {
        None
    };
    let baked = key.as_ref().and_then(baked_frames);
    let frames = if let Some(baked) = &baked {
        baked.frames.clone()
    } else {
        bake_frames(&target, channel, model, start, end, dpr)?
    };
    let effect = if let Some(copy) = baked
        .as_ref()
        .map(|baked| baked.copy_animation(target.element))
        .transpose()?
        .flatten()
    {
        copy
    } else {
        let options = Object::new();
        let duration = end - start + END_HOLD_SECONDS;
        field(&options, "duration", &JsValue::from_f64(duration * 1000.0))?;
        field(&options, "fill", &JsValue::from_str("both"))?;
        if let Some(pseudo) = target.pseudo {
            field(&options, "pseudoElement", &JsValue::from_str(pseudo))?;
        }
        method(target.element, "animate")?.call2(target.element, &frames, &options)?
    };
    if baked.is_none()
        && let Some(key) = key
    {
        remember_frames(key, frames, &effect);
    }
    if is_browser_start {
        // Cancelling an effect before its first committed frame rejects `ready`.
        if let Ok(ready) = Reflect::get(&effect, &JsValue::from_str("ready"))
            && let Ok(catch) = method(&ready, "catch")
        {
            let ignore = Closure::<dyn FnMut(JsValue)>::new(|_| {}).into_js_value();
            let _ = catch.call1(&ready, &ignore);
        }
    } else {
        Reflect::set(
            &effect,
            &JsValue::from_str("startTime"),
            &JsValue::from_f64(start * 1000.0),
        )?;
    }
    Ok(effect)
}

fn write_frame_value(
    frame: &Object,
    #[cfg(feature = "motion-internals")] target: &BakeTarget<'_>,
    #[cfg(not(feature = "motion-internals"))] _target: &BakeTarget<'_>,
    channel: PaintChannel,
    model: &Model,
    time: f64,
) -> Result<(), JsValue> {
    #[cfg(feature = "motion-internals")]
    if let Some(custom) = target.custom {
        let x = model.presented_value(Property::X, time);
        field(
            frame,
            &custom.property.name,
            &custom.property.text(x).into(),
        )?;
        if let Some(companion) = &custom.companion {
            let text = companion.property.text((companion.map)(x));
            field(frame, &companion.property.name, &text.into())?;
        }
        return Ok(());
    }
    field(
        frame,
        channel.name(),
        &channel.text(model, time, false).into(),
    )
}

fn bake_frames(
    target: &BakeTarget<'_>,
    channel: PaintChannel,
    model: &Model,
    start: f64,
    end: f64,
    dpr: f64,
) -> Result<Array, JsValue> {
    let frames = Array::new();
    let duration = end - start + END_HOLD_SECONDS;
    let times = sample_times(model, channel, start, end, dpr);
    let write = |time, offset: f64| {
        let frame = Object::new();
        field(&frame, "offset", &JsValue::from_f64(offset.clamp(0.0, 1.0)))?;
        write_frame_value(&frame, target, channel, model, time)?;
        frames.push(&frame);
        Ok::<_, JsValue>(())
    };
    for time in times {
        write(time, (time - start) / duration)?;
    }
    // A compositor effect can reach its endpoint while the main thread is blocked.
    write(end, 1.0)?;
    Ok(frames)
}

fn sample_times(model: &Model, channel: PaintChannel, start: f64, end: f64, dpr: f64) -> Vec<f64> {
    let mut scale = 1.0;
    loop {
        let mut times = vec![start, end];
        for &property in channel.properties() {
            let Some(track) = model.tracks[property.index()]
                .as_ref()
                .filter(|track| !track.is_jump())
            else {
                continue;
            };
            let from = start.max(track.origin());
            let to = end.min(track.end());
            if to <= from {
                continue;
            }
            let tolerance =
                property.tolerance() * scale / if property.is_translate() { dpr } else { 1.0 };
            times.extend(shared_sample_times(track, start, end, tolerance, || {
                let sample = |time| model.presented_value(property, time);
                let steps = (((to - from) * 30.0).ceil() as usize).max(1);
                let mut sampled = vec![from];
                for step in 0..steps {
                    let a = from + (to - from) * step as f64 / steps as f64;
                    let b = from + (to - from) * (step + 1) as f64 / steps as f64;
                    split_samples(&sample, tolerance, a, b, 0, &mut sampled);
                }
                sampled
            }));
        }
        times.sort_unstable_by(f64::total_cmp);
        times.dedup();
        if times.len() <= 1200 || scale >= 64.0 {
            return times;
        }
        scale *= 2.0;
    }
}

fn split_samples(
    sample: &impl Fn(f64) -> f64,
    tolerance: f64,
    left: f64,
    right: f64,
    depth: u8,
    times: &mut Vec<f64>,
) {
    let start = sample(left);
    let end = sample(right);
    let needs_split = depth < 10
        && right - left > 0.00025
        && [0.25, 0.5, 0.75].into_iter().any(|ratio| {
            let value = sample(left + (right - left) * ratio);
            (value - (start + (end - start) * ratio)).abs() > tolerance
        });
    if needs_split {
        let mid = f64::midpoint(left, right);
        split_samples(sample, tolerance, left, mid, depth + 1, times);
        split_samples(sample, tolerance, mid, right, depth + 1, times);
    } else {
        times.push(right);
    }
}
