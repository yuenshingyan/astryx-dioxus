const id = await dioxus.recv();
const root = document.querySelector(`[data-astryx-chat-scroll="${CSS.escape(id)}"]`);
const area = root?.querySelector(':scope > .astryx-chat-layout__messages');
const dock = root?.querySelector(':scope > .astryx-chat-layout__dock');
if (!root || !area || !dock) return;
const doc = root.ownerDocument;
const ownerKey = Symbol.for('astryx.dioxus.chatScrollOwners');
const owners = doc[ownerKey] ??= new WeakMap();

const connect = ([mode, id]) => {
  const documentScroller = doc.scrollingElement;
  const target = mode === 'root' ? root : mode === 'document' ? documentScroller : doc.getElementById(id);
  if (!target || (mode === 'ancestor' && (target === root || !target.contains(root)))) return;
  const owner = owners.get(target);
  if (owner?.isConnected) return;
  owners.set(target, root);

  const isDocument = target === documentScroller;
  const scrollEvents = isDocument ? doc : target;
  let isPinned = true;
  let lastReported;
  const report = () => {
    isPinned = target.scrollHeight - target.clientHeight - target.scrollTop <= 1;
    if (lastReported !== isPinned) {
      lastReported = isPinned;
      dioxus.send(!isPinned);
    }
  };
  const jump = () => {
    target.scrollTo({top: target.scrollHeight, behavior: 'instant'});
    report();
  };
  const updateDockRoom = () => {
    if (mode !== 'root') {
      // A fixed dock is out of flow; reserve its actual height in the transcript.
      area.style.setProperty('--_chat-dock-room', `${dock.offsetHeight}px`);
    }
  };
  const resize = () => {
    updateDockRoom();
    if (isPinned) jump();
    else report();
  };
  scrollEvents.addEventListener('scroll', report, {passive: true});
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
      jump();
    },
    disconnect() {
      scrollEvents.removeEventListener('scroll', report);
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
      if (!connection) dioxus.send(false);
    }
  }
} finally {
  connection?.disconnect();
}
