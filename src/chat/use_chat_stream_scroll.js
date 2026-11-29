const id = await dioxus.recv();
const root = document.querySelector(`[data-astryx-chat-scroll="${CSS.escape(id)}"]`);
const area = root?.querySelector(':scope > .astryx-chat-layout__messages');
const dock = root?.querySelector(':scope > .astryx-chat-layout__dock');
if (!root || !area || !dock) return;
const doc = root.ownerDocument;
const ownerKey = Symbol.for('astryx.dioxus.chatScrollOwners');
const owners = doc[ownerKey] ??= new WeakMap();
const lockThreshold = 10;
const buttonThreshold = 100;
const newMessages = trackChatNewMessages(area);

const connect = ([mode, id]) => {
  const documentScroller = doc.scrollingElement;
  const target = mode === 'root' ? root : mode === 'document' ? documentScroller : doc.getElementById(id);
  if (!target || (mode === 'ancestor' && (target === root || !target.contains(root)))) return;
  const owner = owners.get(target);
  if (owner?.isConnected) return;
  owners.set(target, root);

  const isDocument = target === documentScroller;
  const scrollEvents = isDocument ? doc : target;
  const anchorValue = target.style.getPropertyValue('overflow-anchor');
  const anchorPriority = target.style.getPropertyPriority('overflow-anchor');
  let isPinned;
  let lastScrollTop = target.scrollTop;
  let lastReported;
  const distanceFromEnd = () => target.scrollHeight - target.clientHeight - target.scrollTop;
  const setPinned = pinned => {
    if (isPinned === pinned) return;
    isPinned = pinned;
    // While following, let only the controller position the transcript. Once
    // unlocked, restore the host's native anchoring for the reading position.
    if (pinned) target.style.setProperty('overflow-anchor', 'none');
    else target.style.setProperty('overflow-anchor', anchorValue, anchorPriority);
  };
  const report = () => {
    const state = newMessages.hasUnread ? 'unread'
      : distanceFromEnd() > buttonThreshold ? 'scrolled-up' : 'hidden';
    if (lastReported !== state) {
      lastReported = state;
      dioxus.send(state);
    }
  };
  const onScroll = () => {
    const top = target.scrollTop;
    if (distanceFromEnd() <= 1) setPinned(true);
    else if (top < lastScrollTop) setPinned(false);
    lastScrollTop = top;
    report();
  };
  const onScrollEnd = () => {
    if (distanceFromEnd() <= lockThreshold) setPinned(true);
  };
  const jump = () => {
    target.scrollTo({top: target.scrollHeight, behavior: 'instant'});
    lastScrollTop = target.scrollTop;
    report();
  };
  const updateDockRoom = () => {
    if (mode !== 'root') {
      // A fixed dock is out of flow; reserve its actual height in the transcript.
      area.style.setProperty('--_chat-dock-room', `${dock.offsetHeight}px`);
    }
  };
  const resize = () => {
    newMessages.update(isPinned);
    updateDockRoom();
    if (isPinned) jump();
    else report();
  };
  setPinned(true);
  scrollEvents.addEventListener('scroll', onScroll, {passive: true});
  scrollEvents.addEventListener('scrollend', onScrollEnd);
  if (isDocument) doc.defaultView.addEventListener('resize', resize);
  resize();
  const nodes = new Set([target, root, area, dock]);
  if (isDocument && doc.body) nodes.add(doc.body);
  const stops = Array.from(nodes, node => observeResize(node, resize, {afterLayout: true}));
  return {
    activate() {
      if (dock.querySelector('.astryx-chat-layout-scroll-button')?.contains(doc.activeElement)) {
        (area.querySelector('[role="log"]') ?? root).focus({preventScroll: true});
      }
      newMessages.dismiss();
      setPinned(true);
      jump();
    },
    disconnect() {
      scrollEvents.removeEventListener('scroll', onScroll);
      scrollEvents.removeEventListener('scrollend', onScrollEnd);
      setPinned(false);
      if (isDocument) doc.defaultView.removeEventListener('resize', resize);
      stops.forEach(stop => stop());
      area.style.removeProperty('--_chat-dock-room');
      if (owners.get(target) === root) owners.delete(target);
    },
  };
};

let connection;
try {
  while (true) {
    const message = await dioxus.recv();
    if (message === false) break;
    if (message === true) {
      connection?.activate();
    } else {
      connection?.disconnect();
      connection = connect(message);
      if (!connection) dioxus.send('hidden');
    }
  }
} finally {
  connection?.disconnect();
}
