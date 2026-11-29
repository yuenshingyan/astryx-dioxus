// Shared action-row behavior for the DropdownMenuItem and ContextMenuItem alias.
const actionRowSelector = '.astryx-dropdown-menu-item--action[role="menuitem"]';
const isActivationKey = event => event.key === 'Enter' || event.key === ' ';

function activateActionRow(row, event) {
  event.preventDefault();
  if (event.repeat || row.matches(':disabled,[aria-disabled="true"]')) return;
  // Dispatch a real DOM click so an anchor retains its native default action.
  const {altKey, ctrlKey, metaKey, shiftKey} = event;
  row.dispatchEvent(new MouseEvent('click', {
    bubbles: true, cancelable: true, composed: true, altKey, ctrlKey, metaKey, shiftKey,
  }));
}

function focusActionRowOnHover(row, event) {
  if (event.pointerType !== 'mouse' || !row || row.matches(':disabled,[aria-disabled="true"]')) return;
  if (row.ownerDocument.activeElement !== row) row.focus({preventScroll: true});
}
