use std::future::Future;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::task::{Context, Poll, Wake, Waker};

use dioxus::prelude::*;
use dioxus_ssr::render;

use self::demo_async::wait_for;
use self::timer::TimerExamples;
use self::timestamp::TimestampExamples;

#[path = "../examples/showcase/demo_async.rs"]
mod demo_async;
#[path = "../examples/showcase/timer.rs"]
mod timer;
#[path = "../examples/showcase/timestamp.rs"]
mod timestamp;

#[derive(Default)]
struct Wakes(AtomicUsize);

impl Wake for Wakes {
    fn wake(self: Arc<Self>) {
        self.0.fetch_add(1, Ordering::Relaxed);
    }
}

#[test]
fn manual_request_waits_and_only_the_first_settlement_counts() {
    let wakes = Arc::new(Wakes::default());
    let waker = Waker::from(wakes.clone());
    let mut cx = Context::from_waker(&waker);
    let (settle, result) = wait_for(None);
    let mut result = std::pin::pin!(result);
    assert_eq!(result.as_mut().poll(&mut cx), Poll::Pending);
    settle(false);
    settle(true);
    assert_eq!(wakes.0.load(Ordering::Relaxed), 1);
    assert_eq!(result.as_mut().poll(&mut cx), Poll::Ready(Some(false)));
}

#[test]
fn canceling_a_pending_request_releases_its_waker() {
    let wakes = Arc::new(Wakes::default());
    let waker = Waker::from(wakes.clone());
    let mut cx = Context::from_waker(&waker);
    let (settle, result) = wait_for(None);
    {
        let mut result = std::pin::pin!(result);
        assert_eq!(result.as_mut().poll(&mut cx), Poll::<Option<()>>::Pending);
        assert_eq!(Arc::strong_count(&wakes), 3);
    }
    assert_eq!(Arc::strong_count(&wakes), 2);
    settle(());
    assert_eq!(wakes.0.load(Ordering::Relaxed), 0);
}

#[test]
fn clock_showcases_render_deterministic_server_values() {
    let mut timer = VirtualDom::new(TimerExamples);
    timer.rebuild_in_place();
    let html = render(&timer);
    assert!(html.contains("id=\"timer-reactive\""), "{html}");
    assert!(html.contains("datetime=\"PT0S\""), "{html}");
    assert!(html.contains(">0s</time>"), "{html}");

    let mut timestamp = VirtualDom::new(TimestampExamples);
    timestamp.rebuild_in_place();
    let html = render(&timestamp);
    for instant in [
        "2025-12-31T23:55:00Z",
        "2025-12-31T22:00:00Z",
        "2025-12-31T00:00:00Z",
    ] {
        assert!(html.contains(&format!("datetime=\"{instant}\"")), "{html}");
    }
}
