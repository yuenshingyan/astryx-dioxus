// Native-dialog routing for explicit useAnnounce outcomes. See THIRD_PARTY_NOTICES.md.
const modalDeliveryFor = anchor => {
  const isDismissed = dialog => !isOpenModal(dialog) ||
    Boolean(dialog.closest('[inert],[aria-hidden="true"],[hidden]')) ||
    dialog.matches('dialog:is([data-astryx-dialog-owner],[data-astryx-sheet])[data-open="false"]');
  // The eval may receive the close handler's words after the renderer has
  // closed the dialog or removed its content. Remember the caller's dialog,
  // not whichever dialog would now contain focus.
  let lastModal = enclosingModalDialog(anchor);
  const remember = () => { lastModal = enclosingModalDialog(anchor) ?? lastModal; };
  const host = anchor.closest('dialog');
  const observer = host ? new MutationObserver(remember) : null;
  for (let dialog = host; dialog; dialog = dialog.parentElement?.closest('dialog')) {
    observer.observe(dialog, {attributes: true, attributeFilter: ['open']});
  }
  const deliveryFor = () => {
    remember();
    const delivery = {
      origin: lastModal?.contains(anchor) || !anchor.isConnected ? lastModal : null,
      resolve() {
        // A native dialog can finish opening before the write frame.
        delivery.origin ??= enclosingModalDialog(anchor);
        const origin = delivery.origin;
        if (!origin) return anchor.isConnected ? document.body : null;
        const open = [...document.querySelectorAll('dialog:modal')];
        const focused = enclosingModalDialog(document.activeElement);
        const exposed = focused ?? (open.length === 1 ? open[0] : null);
        if (!isDismissed(origin)) {
          // Do not expose a covered caller's ordinary status in a higher modal.
          return anchor.isConnected && exposed === origin ? origin : null;
        }
        if (exposed && !isDismissed(exposed)) return exposed;
        // An exiting top-layer modal can still isolate everything behind it.
        return open.length ? 'hold' : document.body;
      },
    };
    return delivery;
  };
  return { deliveryFor, disconnect: () => observer?.disconnect() };
};
