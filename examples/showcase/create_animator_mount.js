// Dioxus owns mounting; the unchanged source recipe owns interaction and motion.
import {mountDeck} from './create_animator.js';
let dispose;
export function mountAnimatorDeckExample() {
  unmountAnimatorDeckExample();
  dispose = mountDeck(document.getElementById('factory-table'), document.getElementById('factory-discard'));
}
export function unmountAnimatorDeckExample() {
  dispose?.();
  dispose = undefined;
}
