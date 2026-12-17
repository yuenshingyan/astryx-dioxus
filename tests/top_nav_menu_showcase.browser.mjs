import {withTarget} from './card_metrics.mjs';
import {checkTopNavMenu} from './top_nav_menu.browser.mjs';
import {checkShowcaseAppearance} from './fixtures/top-nav-menu-closure/showcase-check.mjs';

await withTarget(async target=>{
  await checkTopNavMenu(target);
  // The preceding native Tab assertion ends on Search. These reference frames
  // are unfocused hover states, not a screenshot of that keyboard-focus ring.
  await target.evaluate(`document.activeElement.blur();for(const menu of document.querySelectorAll('#top-nav-menu-examples [popover]'))if(menu.matches(':popover-open'))menu.hidePopover()`);
  await checkShowcaseAppearance(target);
});
