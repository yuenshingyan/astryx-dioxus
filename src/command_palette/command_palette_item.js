// CommandPaletteItem.tsx's standalone effect; in-palette scrolling stays owned
// by the shared parent. Retain native auto behavior and nearest-block alignment.
export function scrollHighlightedItem(element) {
  element.scrollIntoView?.({block: 'nearest'});
}
