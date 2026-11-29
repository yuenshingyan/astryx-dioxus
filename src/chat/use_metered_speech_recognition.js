const SpeechRecognition = window.SpeechRecognition ?? window.webkitSpeechRecognition;
const isSupported = typeof SpeechRecognition === 'function';
let session;
let audio;

function send(transcript = null, error = null) {
  const meter = session?.isListening
    ? [session.isSpeaking, session.volume, session.bands]
    : null;
  dioxus.send([isSupported, meter, transcript, error]);
}

function getAudio() {
  if (!audio) {
    const AudioContext = window.AudioContext ?? window.webkitAudioContext;
    if (!AudioContext) return;
    try {
      audio = new AudioContext();
    } catch {
      return;
    }
  }
  if (audio.state === 'suspended') void audio.resume().catch(() => {});
  return audio;
}

function playCue(isStarting) {
  if (!audio || audio.state !== 'running' || /iPad|iPhone|iPod/.test(navigator.userAgent)) return;
  const pitches = isStarting ? [392, 523] : [523, 392];
  const now = audio.currentTime;
  for (const [index, pitch] of pitches.entries()) {
    const start = now + index * 0.07;
    const osc = audio.createOscillator();
    const gain = audio.createGain();
    osc.frequency.value = pitch;
    gain.gain.setValueAtTime(0.12, start);
    gain.gain.exponentialRampToValueAtTime(0.001, start + 0.06);
    osc.connect(gain).connect(audio.destination);
    osc.onended = () => { osc.disconnect(); gain.disconnect(); };
    osc.start(start);
    osc.stop(start + 0.06);
  }
}

async function startMeter(current) {
  const context = audio;
  if (!context || !navigator.mediaDevices?.getUserMedia) return;
  try {
    const stream = await navigator.mediaDevices.getUserMedia({ audio: true });
    if (session !== current || current.isStopping) {
      stream.getTracks().forEach(track => track.stop());
      return;
    }
    current.stream = stream;
    const source = context.createMediaStreamSource(stream);
    current.source = source;
    const analyser = context.createAnalyser();
    analyser.fftSize = 256;
    analyser.smoothingTimeConstant = 0.5;
    source.connect(analyser);
    const bins = new Uint8Array(analyser.frequencyBinCount);
    const noiseFloor = new Uint8Array(bins.length);
    const splits = [3, 6, 11, 18, bins.length];
    let calibrationFrames = 30;
    function sample() {
      analyser.getByteFrequencyData(bins);
      if (calibrationFrames > 0) {
        calibrationFrames--;
        for (let i = 0; i < bins.length; i++) noiseFloor[i] = Math.max(noiseFloor[i], bins[i]);
      } else {
        const level = i => Math.max(0, bins[i] - noiseFloor[i] * 1.1) / 255;
        current.volume = bins.reduce((sum, _, i) => sum + level(i), 0) / bins.length;
        let start = 1;
        current.bands = splits.map(end => {
          let sum = 0;
          for (let i = start; i < end; i++) sum += level(i);
          const average = sum / (end - start);
          start = end;
          return average;
        });
        send();
      }
      current.frame = requestAnimationFrame(sample);
    }
    current.frame = requestAnimationFrame(sample);
  } catch {
    // Recognition can still work when separate microphone metering is unavailable.
    stopMeter(current);
  }
}

function stopMeter(current) {
  if (current.frame !== undefined) cancelAnimationFrame(current.frame);
  current.frame = undefined;
  current.source?.disconnect();
  current.source = undefined;
  current.stream?.getTracks().forEach(track => track.stop());
  current.stream = undefined;
}

function finish(current, { abort = false, error = null, notify = true } = {}) {
  if (session !== current) return;
  session = undefined;
  const r = current.recognition;
  r.onstart = r.onend = r.onresult = r.onerror = r.onnomatch = r.onspeechstart = r.onspeechend = null;
  stopMeter(current);
  if (abort) {
    try { r.abort(); } catch { /* The recognizer may already have ended. */ }
  }
  if (notify) {
    send(null, error);
    if (current.hasSounds && current.isListening) playCue(false);
  }
}

function toggle([lang, hasSounds]) {
  if (session) {
    if (session.isStopping || !session.isListening) return;
    session.isStopping = true;
    stopMeter(session);
    try {
      session.recognition.stop();
    } catch {
      finish(session, { abort: true, error: 'stop-failed' });
    }
    return;
  }
  try {
    const recognition = new SpeechRecognition();
    recognition.lang = lang;
    recognition.continuous = true;
    recognition.interimResults = true;
    const current = { recognition, hasSounds, isListening: false, isSpeaking: false,
      isStopping: false, volume: 0, bands: [0, 0, 0, 0, 0] };
    session = current;
    recognition.onstart = () => {
      current.isListening = true;
      send();
      void startMeter(current);
      if (hasSounds) playCue(true);
    };
    recognition.onend = () => finish(current);
    recognition.onerror = event => finish(current, { abort: true, error: event.error || 'recognition-failed' });
    recognition.onnomatch = () => send(null, 'no-speech');
    recognition.onspeechstart = () => { current.isSpeaking = true; send(); };
    recognition.onspeechend = () => { current.isSpeaking = false; send(); };
    recognition.onresult = event => {
      let interim = '';
      for (let i = 0; i < event.results.length; i++) {
        const result = event.results[i];
        const text = result[0]?.transcript ?? '';
        if (!result.isFinal) interim += text;
        else if (i >= event.resultIndex) send([true, text]);
      }
      send([false, interim]);
    };
    getAudio();
    recognition.start();
  } catch {
    if (session) finish(session, { abort: true, error: 'start-failed' });
    else send(null, 'start-failed');
  }
}

send();
if (!isSupported) return;
try {
  for (;;) {
    const command = await dioxus.recv();
    if (command === null) break;
    toggle(command);
  }
} finally {
  if (session) finish(session, { abort: true, notify: false });
  if (audio && audio.state !== 'closed') void audio.close().catch(() => {});
}
