// Adapted from Astryx longPressDetector and inputAge. See THIRD_PARTY_NOTICES.md.

function eventTime(clock, stamp) {
  if (!Number.isFinite(stamp) || stamp <= 0) return undefined;
  const now = clock.now();
  const epochDelta = Date.now() - stamp;
  return Math.abs(epochDelta) < Math.abs(now - stamp) ? now - epochDelta : stamp;
}

export class LongPressDetector {
  #target;
  #report;
  #listeners = new AbortController();
  #disabled = true;
  #delay;
  #tolerance;
  #pending;

  constructor(target, report) {
    this.#target = target;
    this.#report = report;
    // Read the original DOM events and settle a completed hold before ordinary lift handlers.
    const options = {capture: true, passive: true, signal: this.#listeners.signal};
    target.addEventListener('touchstart', this.#start, options);
    target.addEventListener('touchmove', this.#move, options);
    target.addEventListener('touchend', this.#end, options);
    target.addEventListener('touchcancel', this.#end, options);
  }

  configure(disabled, delay, tolerance) {
    this.#disabled = disabled;
    this.#delay = delay;
    this.#tolerance = tolerance;
    if (disabled) this.#cancel();
  }

  disconnect() {
    this.#cancel();
    this.#listeners.abort();
  }

  #cancel() {
    const press = this.#pending;
    if (!press) return;
    this.#pending = undefined;
    press.view.clearTimeout(press.timer);
    press.document.removeEventListener('touchstart', this.#otherFinger, true);
  }

  #fire() {
    const press = this.#pending;
    if (!press) return;
    this.#cancel();
    if (this.#target.isConnected) this.#report(press.x, press.y);
  }

  #fireIfDue(event) {
    const press = this.#pending;
    if (press?.deadline !== undefined && eventTime(press.view.performance, event.timeStamp) >= press.deadline) {
      this.#fire();
    }
  }

  #otherFinger = event => {
    // A second finger can land on a different element, outside this target's event path.
    if (event.touches.length > 1) {
      this.#fireIfDue(event);
      this.#cancel();
    }
  };

  #start = event => {
    if (this.#disabled || event.touches.length !== 1 || !this.#target.isConnected) return;
    this.#cancel();
    const touch = event.touches[0];
    const document = this.#target.ownerDocument;
    const view = event.view ?? document.defaultView;
    if (!view) return;
    const clock = view.performance;
    const start = eventTime(clock, event.timeStamp);
    const deadline = start === undefined ? undefined : start + this.#delay;
    const remaining = deadline === undefined ? this.#delay : Math.min(this.#delay, Math.max(0, deadline - clock.now()));
    const press = {id: touch.identifier, x: touch.clientX, y: touch.clientY, view, deadline, document};
    this.#pending = press;
    document.addEventListener('touchstart', this.#otherFinger, {capture: true, passive: true});
    press.timer = view.setTimeout(() => {
      if (this.#pending !== press) return;
      // Give queued touch input a chance to cancel a short hold when the timer runs late.
      if (deadline !== undefined && clock.now() > deadline) {
        press.timer = view.setTimeout(() => {
          if (this.#pending === press) this.#fire();
        }, 0);
      } else {
        this.#fire();
      }
    }, Math.ceil(remaining));
  };

  #move = event => {
    this.#fireIfDue(event);
    const press = this.#pending;
    if (!press) return;
    const touch = event.touches[0];
    if (event.touches.length !== 1 || touch.identifier !== press.id ||
        Math.abs(touch.clientX - press.x) > this.#tolerance ||
        Math.abs(touch.clientY - press.y) > this.#tolerance) {
      this.#cancel();
    }
  };

  #end = event => {
    const press = this.#pending;
    if (!press || !Array.from(event.changedTouches).some(touch => touch.identifier === press.id)) return;
    this.#fireIfDue(event);
    this.#cancel();
  };
}
