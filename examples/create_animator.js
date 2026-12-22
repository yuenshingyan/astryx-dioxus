// Fixture-only ownership; actual behavior stays in the original factory/recipe.
import {createAnimator,createAttachableAnimator} from '../src/animator/create_animator.js';
import {mountDeck} from './showcase/create_animator.js';
import * as spring from '../src/motion/spring.js';
import * as decay from '../src/motion/decay.js';
import {springs} from '../src/motion/uikit/springs.js';
const owned=new Set();let releaseDeck=null,releaseExit=null;
export function cleanupAnimatorFactoryFixture(){
  if(releaseExit){releaseExit();releaseExit=null;}
  if(releaseDeck){releaseDeck();releaseDeck=null;}
  for(const animator of owned)animator.destroy();
  owned.clear();delete window.__animatorFactory;
}
export function mountAnimatorFactoryFixture(){
  cleanupAnimatorFactoryFixture();
  const mount=()=>{
    if(releaseDeck)releaseDeck();
    releaseDeck=mountDeck(document.getElementById('factory-table'),document.getElementById('factory-discard'));
  };
  window.__animatorFactory={
    spring,decay,springs,
    create(element){const animator=createAnimator(element);owned.add(animator);return animator;},
    attachable(){const pair=createAttachableAnimator();owned.add(pair.animator);return pair;},
    mountDeck:mount,
    unmountDeck(){if(releaseDeck){releaseDeck();releaseDeck=null;}},
    cleanup:cleanupAnimatorFactoryFixture,
  };
  mount();
  // This separate caller example tests the documented focus-before-removal
  // rule. The pinned card is deliberately not made focusable or rewritten.
  const box=document.getElementById('factory-exit');
  const descendant=document.getElementById('factory-exit-descendant');
  const control=document.getElementById('factory-exit-control');
  const status=document.getElementById('factory-exit-status');
  const animator=createAnimator(box);owned.add(animator);let isExiting=false;
  const exit=async()=>{
    if(isExiting)return;
    isExiting=true;
    control.focus({preventScroll:true});
    await animator.animate({x:400,opacity:0});
    animator.destroy();box.remove();status.textContent='Example removed';
  };
  const click=()=>void exit();
  const key=event=>{if(event.key==='Delete'){event.preventDefault();void exit();}};
  control.addEventListener('click',click);descendant.addEventListener('keydown',key);
  releaseExit=()=>{control.removeEventListener('click',click);descendant.removeEventListener('keydown',key);animator.destroy();};
}
