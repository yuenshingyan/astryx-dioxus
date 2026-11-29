const owner = await dioxus.recv();
const input = document.querySelector(`[data-date-input-owner="${CSS.escape(owner)}"]`);
if (!input) return;
const announcer = installAnnounce().createAnnouncer();
let previousMessage = input.dataset.dateInputCallerError;
let previousRejection = input.dataset.dateInputRejection;
const observer = new MutationObserver(() => {
  const {dateInputCallerError: message, dateInputRejection: rejection} = input.dataset;
  announcer.withdrawPending();
  // Field announces a changed message. Repeat only when the displayed caller
  // message stays the same but now describes a new rejected entry.
  if (message && message === previousMessage && rejection && rejection !== previousRejection) {
    announcer.announce(input, message, () => input.isConnected &&
      input.dataset.dateInputRejection === rejection, 'assertive');
  }
  previousMessage = message;
  previousRejection = rejection;
});
observer.observe(input, {attributes: true, attributeFilter: ['data-date-input-caller-error', 'data-date-input-rejection']});
const query = matchMedia('(pointer: coarse)');
const date = new Date();
const datePart = (part, length = 2) => String(part).padStart(length, '0');
dioxus.send(`${datePart(date.getFullYear(), 4)}-${datePart(date.getMonth() + 1)}-${datePart(date.getDate())}`);
const update = () => dioxus.send(query.matches);
query.addEventListener('change', update);
update();
try { await dioxus.recv(); }
finally {
  query.removeEventListener('change', update);
  observer.disconnect();
  announcer.dispose();
}
