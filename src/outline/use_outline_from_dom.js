export class ArticleObserver {
  #observer;

  constructor(article, report) {
    const collect = () => {
      report(Array.from(article.querySelectorAll('h1,h2,h3,h4,h5,h6'), heading => [
        heading.id, heading.textContent.trim(), Number(heading.localName.slice(1)),
      ]).filter(([id, label]) => id && label));
    };

    const Observer = article.ownerDocument.defaultView?.MutationObserver;
    if (Observer) {
      this.#observer = new Observer(collect);
      this.#observer.observe(article, {
        subtree: true, childList: true, characterData: true, attributes: true, attributeFilter: ['id'],
      });
    }
    collect();
  }

  disconnect() {
    this.#observer?.disconnect();
  }
}
