const [id, action, index] = await dioxus.recv();
const detail = {action, index, canScroll: false};
// Each query gets its own result rather than consuming another caller's reply.
document.getElementById(id)?.dispatchEvent(new CustomEvent('astryx-carousel-request', {detail}));
return detail.canScroll;
