function fit(widths, available, gap, indicatorWidth, minimum, fromStart) {
  const floor = Math.min(minimum, widths.length);
  let used = 0;
  let count = 0;
  while (count < widths.length) {
    const width = fromStart ? widths[widths.length - count - 1] : widths[count];
    const candidate = used + width + (count > 0 ? gap : 0);
    // The pinned single-row loop reserves indicator space until the last item.
    const reserve = count + 1 === widths.length ? 0 :
      indicatorWidth + (count > 0 || indicatorWidth > 0 ? gap : 0);
    if (candidate + reserve > available && count >= floor) break;
    used = candidate;
    count++;
  }
  return count;
}

export class OverflowController {
  constructor(report) {
    this.report = report;
    this.resize = new ResizeObserver(() => this.schedule());
    this.mutations = new MutationObserver(() => this.observeSizes());
  }

  configure(itemCount, gap, minimum, fromStart, observeParent) {
    const parentChanged = this.observeParent !== observeParent;
    Object.assign(this, {itemCount, gap, minimum, fromStart, observeParent});
    if (parentChanged) this.observeSizes();
    else this.schedule();
  }

  attachContainer(container) {
    this.container = container;
    this.observeSizes();
  }

  attachMeasure(measure) {
    this.mutations.disconnect();
    this.measure = measure;
    this.mutations.observe(measure, {childList: true});
    this.observeSizes();
  }

  observeSizes() {
    this.resize.disconnect();
    if (this.container) {
      const parent = this.observeParent && this.container.parentElement;
      if (parent) this.resize.observe(parent);
      else this.resize.observe(this.container, {box: 'border-box'});
    }
    if (this.measure) {
      for (const child of this.measure.children) this.resize.observe(child, {box: 'border-box'});
    }
    this.schedule();
  }

  schedule() {
    if (!this.container || !this.measure || this.frame !== undefined) return;
    this.frame = requestAnimationFrame(() => {
      this.frame = undefined;
      this.update();
    });
  }

  update() {
    const parent = this.observeParent && this.container.parentElement;
    let available = this.container.offsetWidth;
    if (parent) {
      const style = getComputedStyle(parent);
      available = parent.clientWidth - parseFloat(style.paddingLeft) - parseFloat(style.paddingRight);
    }
    const children = this.measure.children;
    const last = this.measure.lastElementChild;
    const indicator = children.length > this.itemCount && last?.hasAttribute('data-overflow-indicator') ? last : null;
    const widths = Array.from(children).slice(0, this.itemCount).map(child => child.offsetWidth);
    const count = fit(widths, available, this.gap, indicator?.offsetWidth ?? 0, this.minimum, this.fromStart);
    if (this.lastCount !== count) {
      this.lastCount = count;
      this.report(count);
    }
  }

  disconnect() {
    this.resize.disconnect();
    this.mutations.disconnect();
    if (this.frame !== undefined) cancelAnimationFrame(this.frame);
    this.frame = this.container = this.measure = undefined;
  }
}
