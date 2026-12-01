// Adapted from Astryx useMediaQuery and watchMediaQuery. See THIRD_PARTY_NOTICES.md.

const watches = new Map();

function listen(list, onChange) {
  if (typeof list.addEventListener === 'function') {
    list.addEventListener('change', onChange);
    return () => list.removeEventListener('change', onChange);
  }
  // Older Safari exposes only the legacy pair.
  if (typeof list.addListener === 'function') {
    list.addListener(onChange);
    return () => list.removeListener(onChange);
  }
  return () => {};
}

export function subscribeToMediaQuery(query, reader) {
  if (typeof globalThis.window?.matchMedia !== 'function') {
    reader(false);
    return { disconnect() {} };
  }

  let watch = watches.get(query);
  if (!watch) {
    const list = window.matchMedia(query);
    const readers = new Set();
    const stop = listen(list, () => {
      for (const each of [...readers]) {
        if (readers.has(each)) each(list.matches);
      }
    });
    watch = { list, readers, stop };
    watches.set(query, watch);
  }

  watch.readers.add(reader);
  reader(watch.list.matches);
  return {
    disconnect() {
      if (!watch.readers.delete(reader) || watch.readers.size !== 0) return;
      watch.stop();
      watches.delete(query);
    },
  };
}
