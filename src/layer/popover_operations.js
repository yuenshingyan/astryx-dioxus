// Adapted from Meta Astryx Layer/popoverOperations.ts at
// 476a3153417dbf75c565f7df05b0784e94ddd59e. Uses utils/sharedRealm owners.
const ownOperationsByDocument = sharedWeakMap('layer/popover-operations/own-operations-by-document', 1);
const browserHidesByDocument = sharedWeakMap('layer/popover-operations/browser-hides-by-document', 1);
const settledCallbacksByDocument = sharedWeakMap('layer/popover-operations/settled-callbacks-by-document', 1);
const browserHidesInFlight = sharedWeakSet('layer/popover-operations/browser-hides-in-flight', 1);

function countPopoverOperations(map, doc, delta) {
  map.set(doc, Math.max(0, (map.get(doc) ?? 0) + delta));
}

function hasPopoverOperations(doc) {
  return (ownOperationsByDocument.get(doc) ?? 0) > 0 ||
    (browserHidesByDocument.get(doc) ?? 0) > 0;
}

function endPopoverOperations(doc) {
  if (!hasPopoverOperations(doc) && settledCallbacksByDocument.has(doc)) {
    queueMicrotask(() => replaySettledPopoverOperations(doc));
  }
}

function replaySettledPopoverOperations(doc) {
  if (hasPopoverOperations(doc)) return;
  const callbacks = settledCallbacksByDocument.get(doc);
  if (callbacks == null) return;
  settledCallbacksByDocument.delete(doc);
  // A thrown callback reaches the page by itself, not at the expense of the
  // callbacks behind it. Callers recheck conditions when their replay runs.
  for (const callback of callbacks) queueMicrotask(callback);
}

function runPopoverOperation(doc, operation) {
  countPopoverOperations(ownOperationsByDocument, doc, 1);
  try {
    operation();
  } finally {
    countPopoverOperations(ownOperationsByDocument, doc, -1);
    endPopoverOperations(doc);
  }
}

function isPopoverOperationInFlight(doc) {
  return (ownOperationsByDocument.get(doc) ?? 0) > 0;
}

function isBrowserHideInFlight(doc) {
  return (browserHidesByDocument.get(doc) ?? 0) > 0;
}

function observeBrowserHide(popover) {
  if (browserHidesInFlight.has(popover)) return;
  browserHidesInFlight.add(popover);
  const doc = popover.ownerDocument;
  countPopoverOperations(browserHidesByDocument, doc, 1);
  const view = doc.defaultView ?? globalThis;
  let timer = null;
  let isDone = false;
  const finish = () => {
    if (isDone) return;
    isDone = true;
    popover.removeEventListener('toggle', finish);
    if (timer != null) {
      view.clearTimeout(timer);
      timer = null;
    }
    browserHidesInFlight.delete(popover);
    countPopoverOperations(browserHidesByDocument, doc, -1);
    endPopoverOperations(doc);
  };
  popover.addEventListener('toggle', finish);
  // A synchronous native hide is over at the next task even if removal means
  // its toggle never arrives. Both completion paths release the loser once.
  timer = view.setTimeout(finish, 0);
}

function afterPopoverOperations(doc, callback) {
  if (!hasPopoverOperations(doc)) {
    callback();
    return;
  }
  const callbacks = settledCallbacksByDocument.get(doc);
  if (callbacks == null) settledCallbacksByDocument.set(doc, [callback]);
  else callbacks.push(callback);
}
