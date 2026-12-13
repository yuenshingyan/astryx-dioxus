const sheetRegistryKey = Symbol.for('astryx.bottom-sheet.registry');

function getSheetRegistry(doc) {
  if (doc[sheetRegistryKey]) return doc[sheetRegistryKey];
  const view = doc.defaultView;
  const members = new Set();
  let modal = [];
  let nonmodal = [];
  let frame = 0;
  let lastPress;
  const stateBatches = new Map();
  let mutationBatch = 0;
  let modalOrder = 0;
  const presented = new Map();
  const markModal = host => { if (!presented.has(host)) presented.set(host, ++modalOrder); };
  const refreshModals = () => {
    for (const host of presented.keys()) if (!host.isConnected || !host.matches(':modal')) presented.delete(host);
    for (const host of doc.querySelectorAll('dialog[open]')) if (host.matches(':modal')) markModal(host);
  };
  const topNativeModal = () => {
    let top;
    for (const [host, order] of presented) {
      if (host.open && !host.hasAttribute('data-sheet-exiting') && order > (presented.get(top) ?? 0)) top = host;
    }
    return top;
  };
  const events = new view.AbortController();
  const focus = node => node?.isConnected && node.focus({preventScroll: true});
  const isRequested = sheet => sheet.host.isConnected && sheet.host.dataset.open === 'true';
  const requestedMode = sheet => sheet.host.dataset.scrim === 'true' ? 'modal' : 'nonmodal';

  const isEligible = sheet => {
    if (!isRequested(sheet)) return false;
    for (let node = sheet.host; node; node = node.parentElement) {
      if (node.hasAttribute('hidden') || node.style.display === 'none') return false;
      const isSheet = node.matches('dialog[data-astryx-sheet]');
      if (isSheet && node.dataset.open !== 'true') return false;
      // A requested sheet may still have the closed dialog's UA display rule.
      // Detect visibility on its wrappers without treating that rule as a hidden ancestor.
      const style = view.getComputedStyle(node);
      if ((!isSheet && style.display === 'none') || style.contentVisibility === 'hidden') return false;
    }
    return true;
  };
  const unrelatedModal = sheet => {
    const top = topNativeModal();
    return top && top !== sheet.host && !top.contains(sheet.host);
  };
  const finalTarget = sheet => {
    const id = sheet.flowRef ?? sheet.host.dataset.finalFocus;
    return (id && doc.getElementById(id)) || sheet.opener;
  };
  const restoreFinal = sheet => {
    focus(finalTarget(sheet));
    if (doc.activeElement !== finalTarget(sheet) && doc.activeElement === doc.body) focus(sheet.opener);
  };
  const prepareOpening = (sheet, previous, opener) => {
    sheet.opener = previous ? previous.opener : opener;
    sheet.flowRef = previous ? previous.flowRef ?? previous.host.dataset.finalFocus ?? '' : null;
  };
  const syncStack = () => {
    const top = modal.at(-1);
    modal.forEach((sheet, index) => {
      sheet.host.dataset.sheetDepth = Math.min(2, modal.length - 1 - index);
      sheet.host.toggleAttribute('data-sheet-dimmer', index === 0);
    });
    if (top) {
      const style = modal[0].host.style;
      const opacity = String(top.scrimOpacity);
      if (style.getPropertyValue('--_sheet-scrim-opacity') !== opacity) style.setProperty('--_sheet-scrim-opacity', opacity);
    }
    doc.documentElement.toggleAttribute('data-astryx-sheet-lock', modal.length !== 0);
  };
  const compareTree = (a, b) => a.host.compareDocumentPosition(b.host) & view.Node.DOCUMENT_POSITION_FOLLOWING ? -1 : 1;
  const recentPress = () => lastPress && view.performance.now() - lastPress.time < 500 ? lastPress.node : null;
  const isDrivenFrom = sheet => sheet.host.contains(recentPress() || doc.activeElement);
  const isReplacement = (stack, closing, opening) => {
    if (closing.length !== 1 || opening.length !== 1 || stack.at(-1) !== closing[0]) return false;
    const from = closing[0].host;
    const to = opening[0].host;
    const batch = stateBatches.get(from);
    return batch !== undefined && batch === stateBatches.get(to) && from.dataset.open !== 'true' &&
      !from.contains(to) && isDrivenFrom(closing[0]);
  };

  const sync = () => {
    frame = 0;
    refreshModals();
    const eligible = [...members].filter(isEligible).sort((a, b) => {
      const aBatch = stateBatches.get(a.host) ?? mutationBatch;
      const bBatch = stateBatches.get(b.host) ?? mutationBatch;
      return aBatch - bBatch || compareTree(a, b);
    });
    const oldModal = modal;
    const oldNonmodal = nonmodal;
    const modalOut = modal.filter(sheet => !eligible.includes(sheet) || requestedMode(sheet) !== 'modal');
    const nonmodalOut = nonmodal.filter(sheet => !eligible.includes(sheet) || requestedMode(sheet) !== 'nonmodal');
    const modalIn = eligible.filter(sheet => requestedMode(sheet) === 'modal' && !modal.includes(sheet));
    const nonmodalIn = eligible.filter(sheet => requestedMode(sheet) === 'nonmodal' && !nonmodal.includes(sheet));
    const isSingleChange = modalOut.length + nonmodalOut.length === 1 && modalIn.length + nonmodalIn.length === 1;
    const replaceModal = isSingleChange && isReplacement(modal, modalOut, modalIn);
    const replaceNonmodal = isSingleChange && isReplacement(nonmodal, nonmodalOut, nonmodalIn);
    const closedTop = modalOut.includes(modal.at(-1)) ? modal.at(-1) : undefined;
    const closedNonmodal = nonmodalOut.find(sheet => sheet.host.contains(doc.activeElement));
    const opener = recentPress()?.closest('button,a[href],input,select,textarea,[tabindex]') || doc.activeElement;
    const retain = (isReplacing, closing) => isReplacing && closing[0].host.dataset.switcher !== 'true' && closing[0].host.isConnected;
    const retainedModal = retain(replaceModal, modalOut);
    const retainedNonmodal = retain(replaceNonmodal, nonmodalOut);
    const topRemaining = modal.findLast(sheet => !modalOut.includes(sheet));
    stateBatches.clear();

    for (const sheet of members) {
      if (!sheet.isExiting) continue;
      const stackChanged = sheet.presentation === 'modal' ? modalOut.length !== 0 : nonmodalOut.length !== 0;
      if (stackChanged || !sheet.host.isConnected || isRequested(sheet) || !sheet.host.getClientRects().length) sheet.hide();
    }
    for (const sheet of [...nonmodalOut].reverse()) if (!retainedNonmodal) sheet.hide();
    // Close covered dialogs before the active dialog so native focus cannot land in
    // a lower sheet that's closing in this same update.
    for (const sheet of modalOut) {
      if (retainedModal) continue;
      if (topRemaining && modal.indexOf(topRemaining) > modal.indexOf(sheet) && !isRequested(sheet) && sheet.host.isConnected) {
        sheet.exitCovered();
      } else sheet.hide();
    }
    modal = [...modal.filter(sheet => !modalOut.includes(sheet)), ...modalIn];
    nonmodal = [...nonmodal.filter(sheet => !nonmodalOut.includes(sheet)), ...nonmodalIn];
    syncStack();

    for (const sheet of modalIn) {
      const previous = replaceModal ? modalOut[0] : null;
      prepareOpening(sheet, previous, opener);
      const animate = !!previous || sheet.hasPresented || !sheet.wasInitiallyRequested;
      sheet.show('modal');
      if (previous && retainedModal) previous.exitTo(sheet);
      if (animate) sheet.enter();
    }
    for (const sheet of nonmodal) {
      const previous = replaceNonmodal && nonmodalIn.includes(sheet) ? nonmodalOut[0] : null;
      if (nonmodalIn.includes(sheet)) prepareOpening(sheet, previous, opener);
      const blocked = unrelatedModal(sheet);
      const didShow = sheet.show(blocked ? 'blocked' : 'nonmodal');
      if (previous && retainedNonmodal) previous.exitTo(sheet);
      if (didShow && !blocked && (!!previous || !sheet.wasInitiallyRequested)) sheet.enter();
    }
    if (!modalIn.length && closedTop) {
      const revealed = modal.at(-1);
      let top = topNativeModal();
      // One noncancelable native close request can close a nested dialog group.
      // Restore a still-requested parent, but never cover an unrelated modal.
      if (revealed && !revealed.host.open && !top) {
        revealed.show('modal');
        top = topNativeModal();
      }
      if (!revealed) {
        restoreFinal(modalOut[0]);
      } else if (top && top !== revealed.host) {
        // A Dialog above the revealed sheet still owns focus; don't try to
        // reach through that dialog to the lower sheet.
        if (top.contains(closedTop.opener)) focus(closedTop.opener);
      } else {
        const opener = closedTop.opener;
        if (revealed.host.contains(opener)) focus(opener);
        if (doc.activeElement !== opener || !revealed.host.contains(opener)) focus(revealed.panel);
      }
    } else if (closedNonmodal && !replaceNonmodal && !modalIn.length) {
      restoreFinal(closedNonmodal);
    }

    // A retained exit is no longer an interactive member of either stack.
    for (const sheet of [...oldModal, ...oldNonmodal]) {
      if (!modal.includes(sheet)) {
        sheet.host.removeAttribute('data-sheet-depth');
        sheet.host.removeAttribute('data-sheet-dimmer');
      }
    }
    for (const sheet of [...modal, ...nonmodal]) {
      sheet.updateKeyboard();
      sheet.updateCloseWatcher();
    }
    if (modalOut.length || nonmodalOut.length || modalIn.length || nonmodalIn.length) lastPress = undefined;
  };
  const schedule = () => {
    if (!frame) frame = view.requestAnimationFrame(sync);
  };
  const observer = new view.MutationObserver(records => {
    mutationBatch += 1;
    for (const {target: node, attributeName} of records) {
      if (attributeName === 'data-open' && node.hasAttribute('data-astryx-sheet')) stateBatches.set(node, mutationBatch);
      if (attributeName === 'open' && node.matches(':modal')) markModal(node);
    }
    if (records.some(record => record.attributeName === 'open')) refreshModals();
    if (records.some(({target: node, type, attributeName}) => {
      if (type === 'childList') return [...members].some(sheet => !sheet.host.isConnected || node.contains(sheet.host));
      if (attributeName === 'open' || attributeName === 'popover') return node.localName === 'dialog';
      if (['data-open', 'data-scrim', 'data-snap-points', 'data-height'].includes(attributeName)) {
        if (attributeName === 'data-snap-points' || attributeName === 'data-height') {
          [...members].find(sheet => sheet.host === node)?.measure();
        }
        return node.localName === 'dialog';
      }
      return [...members].some(sheet => node.contains(sheet.host));
    })) schedule();
  });
  observer.observe(doc, {subtree: true, childList: true, attributes: true, attributeFilter: [
    'data-open', 'data-scrim', 'data-height', 'data-snap-points', 'open', 'popover', 'hidden', 'class', 'style',
  ]});
  doc.addEventListener('toggle', schedule, {capture: true, signal: events.signal});
  view.addEventListener('resize', schedule, {signal: events.signal});
  // Capture before a pointer or keyboard activation changes the controlling state.
  for (const type of ['pointerdown', 'click']) {
    doc.addEventListener(type, event => {
      lastPress = {node: event.target, time: view.performance.now()};
    }, {capture: true, signal: events.signal});
  }
  doc.addEventListener('keydown', () => { lastPress = undefined; }, {capture: true, signal: events.signal});
  const registry = {
    add(sheet) { members.add(sheet); schedule(); },
    remove(sheet) {
      members.delete(sheet);
      sheet.hide();
      if (members.size) schedule();
      else {
        observer.disconnect();
        events.abort();
        view.cancelAnimationFrame(frame);
        if (modal.length) restoreFinal(modal[0]);
        doc.documentElement.removeAttribute('data-astryx-sheet-lock');
        delete doc[sheetRegistryKey];
      }
    },
    schedule,
    markModal,
    forgetModal: host => presented.delete(host),
    syncStack,
    canInteract(sheet) {
      return !sheet.isExiting && sheet.presentation !== 'blocked' && !unrelatedModal(sheet) &&
        (modal.includes(sheet) ? modal.at(-1) === sheet : nonmodal.includes(sheet));
    },
    isTopNonmodal(sheet) { return nonmodal.findLast(member => registry.canInteract(member)) === sheet; },
  };
  doc[sheetRegistryKey] = registry;
  return registry;
}
