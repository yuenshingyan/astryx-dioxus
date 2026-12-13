// The root owns the open path; submenu panels and their rows stay mounted.
function createSubMenus({surface, root, trigger, isOpen, isSheet = () => false, listen}) {
  const doc = surface.ownerDocument;
  const coarse = doc.defaultView.matchMedia('(pointer: coarse)');
  const panelSelector = '[data-dropdown-sub-menu]';
  const branchSelector = '[data-dropdown-sub-menu-trigger]';
  const rowSelector = '[role="menuitem"],[role="menuitemcheckbox"],[role="menuitemradio"]';
  const rowOf = node => node?.closest?.(rowSelector);
  const levelOf = node => node?.closest?.('[role="menu"]');
  const focus = node => node?.focus({preventScroll: true});
  const disabled = row => !row || row.matches(':disabled,[aria-disabled="true"]');
  const visible = node => node.getClientRects().length && !node.closest('[hidden],[inert],[aria-hidden="true"]') && getComputedStyle(node).visibility === 'visible';
  const rows = list => [...list.querySelectorAll(rowSelector)].filter(row => levelOf(row) === list && visible(row));
  const owns = node => node?.closest?.('[data-menu-list],.astryx-context-menu') === surface;
  const branchOf = node => owns(node) ? node.closest(branchSelector) : null;
  const panelOf = branch => doc.getElementById(branch.getAttribute('aria-controls'));
  const levels = [];
  let isCoarse;
  let hovered;
  let pendingHover;
  let openTimer;
  let blurTimer;

  const drill = panel => panel.dataset.dropdownSubMenu === 'drill-in' ||
    (panel.dataset.dropdownSubMenu === 'adaptive' && (isSheet() || isCoarse));
  const bodyFor = panel => panel.querySelector(':scope > .astryx-dropdown-sub-menu__body');
  const listFor = panel => panel.getAttribute('role') === 'dialog' ? bodyFor(panel)?.querySelector(':scope > [role="menu"]') : panel;
  const forwardKey = node => getComputedStyle(node).direction === 'rtl' ? 'ArrowLeft' : 'ArrowRight';
  const inside = (level, node) => node instanceof Node && level.panel.contains(node);
  const hoveredWithin = (level, node) => node instanceof Node && (inside(level, node) || level.branch.contains(node));
  const clearOpenTimer = () => {
    clearTimeout(openTimer);
    pendingHover = undefined;
  };
  const clearHideTimer = level => {
    clearTimeout(level.hideTimer);
    level.hideTimer = undefined;
    level.closeOnBlur = false;
  };

  function report(level, open) {
    level.branch.setAttribute('aria-expanded', String(open));
    level.panel.toggleAttribute('data-sub-menu-open', open);
    level.panel.dispatchEvent(new Event('astryx-sub-menu-visibility'));
  }

  function engageModal(level) {
    if (!level.modal || level.inert.length) return;
    // The naming row becomes inert below. Chromium can otherwise resolve its
    // descendants inconsistently (even including the decorative caret). Keep
    // the name read before hiding/inerting peers for this modal's lifetime.
    for (const target of [level.panel, level.list]) {
      level.names.push({target, labelledBy: target.getAttribute('aria-labelledby'), label: target.getAttribute('aria-label')});
      target.removeAttribute('aria-labelledby');
      target.setAttribute('aria-label', level.label);
    }
    for (let node = level.panel; node.parentElement && node !== doc.body; node = node.parentElement) {
      for (const sibling of node.parentElement.children) {
        if (sibling !== node && sibling instanceof HTMLElement && !sibling.inert) {
          sibling.inert = true;
          level.inert.push(sibling);
        }
      }
    }
  }

  function closeLevels(depth = 0) {
    clearOpenTimer();
    while (levels.length > depth) {
      const level = levels.pop();
      clearHideTimer(level);
      for (const node of level.inert) node.inert = false;
      for (const {target, labelledBy, label} of level.names) {
        if (labelledBy === null) target.removeAttribute('aria-labelledby');
        else target.setAttribute('aria-labelledby', labelledBy);
        if (label === null) target.removeAttribute('aria-label');
        else target.setAttribute('aria-label', label);
      }
      if (level.drilled) {
        level.panel.removeAttribute('data-dropdown-drilled');
        for (const node of level.hidden) {
          node.hidden = false;
          node.removeAttribute('data-sub-menu-hidden-peer');
        }
      } else if (level.panel.matches(':popover-open')) level.panel.hidePopover();
      report(level, false);
    }
  }

  function closeLevel(level, restoreFocus) {
    const depth = levels.indexOf(level);
    if (depth < 0) return;
    closeLevels(depth);
    if (restoreFocus) focus(level.branch);
  }

  function focusEntry(level, first) {
    const items = first ? rows(level.list).filter(row => !disabled(row)) : [];
    focus(items.find(row => !row.hasAttribute('data-dropdown-back')) ?? items[0] ?? level.list);
  }

  function accessibleLabel(element) {
    if (!element) return '';
    const refs = element.getAttribute('aria-labelledby')?.trim().split(/\s+/) ?? [];
    const referenced = refs.map(id => doc.getElementById(id)?.textContent?.trim()).filter(Boolean).join(' ');
    return referenced || element.getAttribute('aria-label')?.trim() ||
      (element.querySelector('.astryx-item__label') ?? element).textContent.trim();
  }

  function setWidth(panel) {
    let width = panel.dataset.subMenuWidth?.trim();
    if (width && /^\d+(\.\d+)?$/.test(width)) width += 'px';
    panel.style.removeProperty('--_sub-menu-width');
    panel.style.removeProperty('--_sub-menu-inline-size');
    if (!width) return;
    if (CSS.supports('min-inline-size', `min(${width}, 100dvi)`)) {
      panel.style.setProperty('--_sub-menu-width', width);
    } else if (CSS.supports('inline-size', width)) {
      panel.style.setProperty('--_sub-menu-inline-size', width);
    }
  }

  function openBranch(branch, mode) {
    if (!isOpen() || disabled(branch) || !visible(branch)) return;
    const panel = panelOf(branch);
    const parent = levelOf(branch);
    if (!panel || !parent?.contains(panel)) return;
    const parentLevel = levels.find(level => level.list === parent);
    if (!parentLevel && parent !== root()) return;
    const depth = levels.indexOf(parentLevel) + 1;
    const current = levels[depth];
    if (current?.panel === panel) {
      if (mode !== 'hover') {
        if (mode === 'first' || (current.hoverOpenedAt !== undefined && performance.now() - current.hoverOpenedAt < 500)) {
          current.hoverOpenedAt = undefined;
          focusEntry(current, true);
        } else closeLevel(current, true);
      }
      return;
    }
    if (mode === 'hover' && current?.modal && inside(current, doc.activeElement)) return;
    closeLevels(depth);
    const list = listFor(panel);
    if (!list) return;
    const drilled = drill(panel);
    const level = {panel, list, branch, drilled, modal: list !== panel, hidden: [], inert: [], names: [],
      label: accessibleLabel(branch),
      hoverOpenedAt: mode === 'hover' ? performance.now() : undefined};
    if (drilled) {
      const back = (level.modal ? list : bodyFor(panel)).querySelector(':scope > [data-dropdown-back]');
      const label = accessibleLabel(parentLevel?.branch ?? trigger());
      back.textContent = label ? back.dataset.backTo.replaceAll('{parent}', () => label) : back.dataset.backLabel;
      // Hide peers rather than moving Dioxus-owned DOM or hiding grouping ancestors.
      for (let node = panel; node !== parent; node = node.parentElement) {
        for (const sibling of node.parentElement.children) {
          if (sibling !== node && sibling instanceof HTMLElement && !sibling.hidden) {
            sibling.hidden = true;
            sibling.setAttribute('data-sub-menu-hidden-peer', '');
            level.hidden.push(sibling);
          }
        }
      }
      panel.setAttribute('data-dropdown-drilled', '');
    } else {
      setWidth(panel);
      panel.showPopover({source: branch});
    }
    levels.push(level);
    report(level, true);
    if (mode !== 'hover') focusEntry(level, mode !== 'pointer' || !drilled);
    if (inside(level, doc.activeElement)) engageModal(level);
  }

  function onHover(event) {
    if (!isOpen() || event.pointerType !== 'mouse') return;
    hovered = event.type === 'pointerout' ? event.relatedTarget : event.target;
    for (const level of levels) {
      if (level.drilled) continue;
      if (hoveredWithin(level, hovered)) clearHideTimer(level);
      else if (hoveredWithin(level, event.target) && !level.hideTimer && !level.closeOnBlur) {
        level.hideTimer = setTimeout(() => {
          level.hideTimer = undefined;
          if (level.modal && inside(level, doc.activeElement)) level.closeOnBlur = true;
          else closeLevel(level, inside(level, doc.activeElement));
        }, Number(level.panel.dataset.subMenuHideDelay));
      }
    }
    const branch = branchOf(hovered);
    if (pendingHover === branch) return;
    clearOpenTimer();
    if (!branch || disabled(branch)) return;
    const panel = panelOf(branch);
    if (!panel || drill(panel) || levels.some(level => level.panel === panel)) return;
    pendingHover = branch;
    openTimer = setTimeout(() => {
      pendingHover = undefined;
      if (branchOf(hovered) === branch) openBranch(branch, 'hover');
    }, Number(panel.dataset.subMenuDelay));
  }

  function onClick(event) {
    if (!isOpen() || event.button !== 0 || !owns(event.target)) return;
    const branch = branchOf(event.target);
    if (!branch) return;
    if (disabled(branch)) {
      event.preventDefault();
      event.stopPropagation();
    } else {
      openBranch(branch, event.detail === 0 ? 'first' : 'pointer');
    }
  }

  function onBranchKey(event) {
    if (!isOpen() || event.isComposing || event.altKey || event.ctrlKey || event.metaKey) return;
    const branch = branchOf(event.target);
    if (!branch || (event.key !== forwardKey(branch) && !isActivationKey(event))) return;
    event.preventDefault();
    event.stopPropagation();
    if (!event.repeat) openBranch(branch, 'first');
  }

  function tabWithin(event, level, fromNested) {
    const controls = region => [...bodyFor(level.panel).querySelectorAll(`:scope > [data-sub-menu-region="${region}"] :is(button,input,select,textarea,a[href],[tabindex],[contenteditable="true"])`)]
      .filter(node => node.tabIndex >= 0 && !disabled(node) && visible(node));
    const stops = [...controls('header'), level.list, ...controls('footer')];
    const index = fromNested || level.list.contains(event.target) ? stops.indexOf(level.list) :
      stops.findIndex(node => node.contains(event.target));
    const step = event.shiftKey ? -1 : 1;
    const next = ((index < 0 ? stops.indexOf(level.list) : index) + step + stops.length) % stops.length;
    event.preventDefault();
    if (stops.length === 1 && !fromNested && level.list.contains(doc.activeElement)) return;
    focus(stops[next]);
  }

  function moveWithin(event, list, row) {
    if (event.altKey || event.ctrlKey || event.metaKey) return false;
    const items = rows(list);
    if (!items.length) return false;
    const index = items.indexOf(row);
    let next;
    switch (event.key) {
      case 'ArrowDown': next = (index + 1) % items.length; break;
      case 'ArrowUp': next = index < 0 ? items.length - 1 : (index + items.length - 1) % items.length; break;
      case 'Home': next = 0; break;
      case 'End': next = items.length - 1; break;
      default: {
        if ([...event.key].length !== 1) return false;
        const letter = event.key.toLocaleLowerCase();
        for (let offset = 1; offset <= items.length; offset++) {
          const candidate = (index + offset) % items.length;
          if (accessibleLabel(items[candidate]).toLocaleLowerCase().startsWith(letter)) { next = candidate; break; }
        }
        if (next === undefined) return false;
      }
    }
    event.preventDefault();
    focus(items[next]);
    items[next].scrollIntoView({block: 'nearest', inline: 'nearest'});
    return true;
  }

  function handleKey(event) {
    if (!isOpen() || !levels.length || event.defaultPrevented || event.isComposing || !owns(event.target)) return false;
    const current = levels.findLast(level => inside(level, event.target));
    const list = levelOf(event.target);
    const row = rowOf(event.target);
    if (event.key === 'Escape' || (current && list === current.list &&
        event.key === (forwardKey(list) === 'ArrowLeft' ? 'ArrowRight' : 'ArrowLeft'))) {
      // A hover-open child hasn't taken focus; Escape still closes the deepest level first.
      event.preventDefault();
      closeLevel(event.key === 'Escape' ? levels.at(-1) : current, true);
      return true;
    }
    if (event.key === 'Tab') {
      const modal = levels.findLast(level => level.modal && inside(level, event.target));
      if (!modal) return false;
      const fromNested = current !== modal;
      closeLevels(levels.indexOf(modal) + 1);
      tabWithin(event, modal, fromNested);
      return true;
    }
    // A header/footer control (including one with its own arrow handling) is not a row.
    if (!current) return false;
    if (list !== current.list) return true;
    if (isActivationKey(event)) {
      if (row?.matches(actionRowSelector)) activateActionRow(row, event);
      else {
        if (event.key === 'Enter' && !event.repeat && row?.matches('a[href]') && !disabled(row)) return true;
        event.preventDefault();
        if (!event.repeat && !disabled(row)) row.click();
      }
      return true;
    }
    return moveWithin(event, list, row);
  }

  function handleBack(row) {
    if (!row?.hasAttribute('data-dropdown-back')) return false;
    const level = levels.find(level => level.list === levelOf(row));
    if (level) closeLevel(level, true);
    return Boolean(level);
  }

  listen(doc, 'click', onClick, {capture: true});
  listen(doc, 'keydown', onBranchKey, {capture: true});
  listen(doc, 'pointerover', onHover);
  listen(doc, 'pointerout', onHover);
  listen(surface, 'pointermove', event => {
    if (isOpen()) focusActionRowOnHover(branchOf(event.target), event);
  });
  listen(surface, 'mousedown', event => {
    const branch = branchOf(event.target);
    if (branch && disabled(branch)) event.preventDefault();
  });
  listen(surface, 'toggle', event => {
    if (event.newState !== 'closed') return;
    // Native root dismissal bypasses the controller's hide() path. Reset
    // both flyouts and drilled views here too, reporting each close once.
    if (event.target === surface) {
      if (!isOpen()) closeLevels();
      return;
    }
    const level = levels.find(item => !item.drilled && item.panel === event.target);
    if (level && !level.panel.matches(':popover-open')) closeLevel(level, inside(level, doc.activeElement));
  }, {capture: true});
  listen(surface, 'focusin', event => {
    for (const level of levels) if (inside(level, event.target)) engageModal(level);
  });
  listen(surface, 'focusout', () => {
    if (!levels.some(level => level.closeOnBlur)) return;
    clearTimeout(blurTimer);
    // Let the browser complete its own focus navigation before checking the new target.
    blurTimer = setTimeout(() => {
      const level = levels.find(item => item.closeOnBlur && !inside(item, doc.activeElement));
      if (level) closeLevel(level, false);
    }, 0);
  });
  const observer = new MutationObserver(() => {
    const level = levels.find(item => !owns(item.branch) || !item.panel.isConnected || disabled(item.branch) || listFor(item.panel) !== item.list);
    if (level) closeLevel(level, inside(level, doc.activeElement));
    for (const item of levels) if (!item.drilled) setWidth(item.panel);
  });
  observer.observe(surface, {subtree: true, childList: true, attributes: true, attributeFilter: ['aria-disabled', 'data-sub-menu-width']});
  return {
    closeLevels,
    menuOpened: () => { isCoarse = coarse.matches; },
    activeList: () => {
      const depth = levels.findIndex(level => !level.drilled);
      return levels[(depth < 0 ? levels.length : depth) - 1]?.list ?? root();
    },
    closeFlyouts: () => {
      const depth = levels.findIndex(level => !level.drilled);
      if (depth >= 0) closeLevels(depth);
    },
    handleKey,
    handleBack,
    destroy: () => {
      observer.disconnect();
      clearTimeout(blurTimer);
      closeLevels();
    },
  };
}
