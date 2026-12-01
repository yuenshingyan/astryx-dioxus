const value = await dioxus.recv();
let timer;
const legacyCopy = () => {
  let didWrite = false;
  const supplyText = event => {
    if (!event.clipboardData) return;
    event.clipboardData.setData('text/plain', value);
    event.preventDefault();
    didWrite = true;
  };
  window.addEventListener('copy', supplyText, true);
  try { return document.execCommand('copy') && didWrite; }
  catch { return false; }
  finally { window.removeEventListener('copy', supplyText, true); }
};
const write = async () => {
  try {
    if (navigator.clipboard == null) return legacyCopy();
    await navigator.clipboard.writeText(value);
    return true;
  } catch { return legacyCopy(); }
};
const cancelled = dioxus.recv();
try {
  const result = await Promise.race([write(), cancelled]);
  if (typeof result !== 'boolean') return null;
  dioxus.send(result);
  await Promise.race([new Promise(resolve => { timer = setTimeout(resolve, 1500); }), cancelled]);
} finally {
  clearTimeout(timer);
}
return null;
