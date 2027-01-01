//! Browser activation deferral from Astryx `utils/browserClickWait.ts`.
//! See `THIRD_PARTY_NOTICES.md`. This wait never swallows an event.

use std::cell::RefCell;
use std::rc::Rc;

use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::{Function, global};
use web_sys::{Element, Node};

use crate::keyboard::keyboard_height::{KeyboardTask, report_keyboard_error};
use crate::utils::input_stream::{
    InputClaim, InputSubscription, InputSubscriptionOptions, subscribe_input,
};
use crate::utils::layout_viewport::property;

pub(crate) const BROWSER_CLICK_WAIT_MS: f64 = 300.0;

/// Whether the trusted browser click completed (and was cancelled), or never came.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum BrowserClickOutcome {
    Clicked { is_cancelled: bool },
    NoClick,
}

struct Wait {
    is_done: bool,
    stop: Option<InputSubscription>,
    timer: Option<KeyboardTask>,
    report: Option<KeyboardTask>,
    callback: Option<Box<dyn FnOnce(BrowserClickOutcome)>>,
}

/// Cancellation and drop remove both the native listener and pending reports.
pub(crate) struct BrowserClickWait(Rc<RefCell<Wait>>);

impl Drop for BrowserClickWait {
    fn drop(&mut self) {
        let mut wait = self.0.borrow_mut();
        wait.is_done = true;
        wait.stop = None;
        wait.timer = None;
        wait.report = None;
        wait.callback = None;
    }
}

fn finish(wait: &Rc<RefCell<Wait>>, outcome: BrowserClickOutcome) {
    let callback = {
        let mut wait = wait.borrow_mut();
        wait.is_done = true;
        wait.stop = None;
        wait.timer = None;
        wait.report = None;
        wait.callback.take()
    };
    if let Some(callback) = callback {
        callback(outcome)
    }
}

pub(crate) fn await_browser_click(
    target: &Element,
    callback: impl FnOnce(BrowserClickOutcome) + 'static,
) -> Result<BrowserClickWait, JsValue> {
    let wait = Rc::new(RefCell::new(Wait {
        is_done: false,
        stop: None,
        timer: None,
        report: None,
        callback: Some(Box::new(callback)),
    }));
    let Some(view) = target
        .owner_document()
        .and_then(|document| document.default_view())
    else {
        let weak = Rc::downgrade(&wait);
        let callback = Closure::once_into_js(move || {
            if let Some(wait) = weak.upgrade()
                && !wait.borrow().is_done
            {
                finish(&wait, BrowserClickOutcome::NoClick);
            }
        });
        let realm = global();
        let queue: Function = property(realm.as_ref(), "queueMicrotask").dyn_into()?;
        queue.call1(realm.as_ref(), &callback)?;
        return Ok(BrowserClickWait(wait));
    };
    let weak = Rc::downgrade(&wait);
    let target = target.clone();
    let callback_view = view.clone();
    let stop = subscribe_input(
        &view,
        "click",
        move |event| {
            let Some(wait) = weak.upgrade() else {
                return Ok(InputClaim::Continue);
            };
            let is_inside = event
                .target()
                .and_then(|target| target.dyn_into::<Node>().ok())
                .is_some_and(|node| target.contains(Some(&node)));
            if wait.borrow().is_done || !event.is_trusted() || !is_inside {
                return Ok(InputClaim::Continue);
            }
            {
                let mut state = wait.borrow_mut();
                state.is_done = true;
                state.stop = None;
                state.timer = None;
            }
            let weak = Rc::downgrade(&wait);
            let report = KeyboardTask::timeout(&callback_view, 0.0, move || {
                if let Some(wait) = weak.upgrade() {
                    finish(
                        &wait,
                        BrowserClickOutcome::Clicked {
                            is_cancelled: event.default_prevented(),
                        },
                    );
                }
            });
            match report {
                Ok(report) => wait.borrow_mut().report = Some(report),
                Err(error) => {
                    // An unavailable browser scheduler cannot safely release geometry
                    // in the capture phase, before activation handlers have run.
                    report_keyboard_error(&callback_view, Err(error.clone()));
                    return Err(error);
                }
            }
            Ok(InputClaim::Continue)
        },
        InputSubscriptionOptions::default(),
    )?;
    wait.borrow_mut().stop = Some(stop);
    let weak = Rc::downgrade(&wait);
    let timer = KeyboardTask::timeout(&view, BROWSER_CLICK_WAIT_MS, move || {
        if let Some(wait) = weak.upgrade()
            && !wait.borrow().is_done
        {
            finish(&wait, BrowserClickOutcome::NoClick);
        }
    })?;
    wait.borrow_mut().timer = Some(timer);
    Ok(BrowserClickWait(wait))
}
