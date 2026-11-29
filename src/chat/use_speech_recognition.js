const Recognition = window.SpeechRecognition ?? window.webkitSpeechRecognition;
if (typeof Recognition !== 'function') return;

let language = '';
let active = null;
let isStopping = false;
const send = (action, text = '') => dioxus.send([action, text]);
send('ready');

function clear(session, abort) {
  session.onstart = session.onresult = session.onerror = session.onend = null;
  active = null;
  isStopping = false;
  if (abort) session.abort();
}

function start() {
  const session = new Recognition();
  const finalized = new Set();
  session.lang = language;
  session.continuous = true;
  session.interimResults = true;
  session.onstart = () => send('listening');
  session.onresult = event => {
    const interim = [];
    const phrases = [];
    for (let index = 0; index < event.results.length; index++) {
      const result = event.results[index];
      const text = result[0]?.transcript.trim();
      if (!text) continue;
      if (!result.isFinal) interim.push(text);
      else if (!finalized.has(index)) {
        finalized.add(index);
        phrases.push(text);
      }
    }
    send('interim', interim.join(' '));
    for (const phrase of phrases) send('final', phrase);
  };
  session.onerror = session.onend = () => {
    clear(session, false);
    send('ready');
  };
  active = session;
  session.start();
}

try {
  for (;;) {
    const [action, text] = await dioxus.recv();
    if (action === 'dispose') break;
    if (action === 'language') language = text;
    if (action !== 'toggle' || isStopping) continue;
    try {
      if (active) {
        isStopping = true;
        active.stop();
      } else {
        start();
      }
    } catch {
      if (active) clear(active, false);
      send('ready');
    }
  }
} finally {
  if (active) clear(active, true);
}
