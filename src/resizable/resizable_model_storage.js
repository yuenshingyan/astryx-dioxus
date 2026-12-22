// Source model storage formats, including pre-collapse width-only entries.
export function loadResizableState(key) {
  try {
    const raw = window.localStorage.getItem('astryx-resizable:' + key);
    if (raw == null) return null;
    const parsed = JSON.parse(raw);
    if (typeof parsed === 'number') {
      if (!Number.isFinite(parsed)) return null;
      return parsed === 0 ? '|1' : String(parsed) + '|u';
    }
    if (typeof parsed === 'object' && parsed != null) {
      const {size, isCollapsed} = parsed;
      const hasSize = typeof size === 'number' && Number.isFinite(size) && size > 0;
      if (hasSize || isCollapsed === true) {
        return (hasSize ? String(size) : '') + '|' + (isCollapsed === true ? '1' : '0');
      }
    }
  } catch {
    // Storage may be unavailable or contain an older malformed entry.
  }
  return null;
}

export function persistResizableState(key, size, isCollapsed) {
  try {
    window.localStorage.setItem('astryx-resizable:' + key, JSON.stringify({size, isCollapsed}));
  } catch {
    // The source deliberately leaves persistence best-effort.
  }
}
