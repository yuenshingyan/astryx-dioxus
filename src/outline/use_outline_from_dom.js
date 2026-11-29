const id = await dioxus.recv();
const article = document.getElementById(id);
if (!article) return;

function collect() {
  dioxus.send(Array.from(article.querySelectorAll('h1,h2,h3,h4,h5,h6'), heading => [
    heading.id, heading.textContent.trim(), Number(heading.localName.slice(1)),
  ]).filter(([id, label]) => id && label));
}

const observer = new MutationObserver(collect);
observer.observe(article, {subtree: true, childList: true, characterData: true, attributeFilter: ['id']});
try {
  collect();
  await dioxus.recv();
} finally {
  observer.disconnect();
}
