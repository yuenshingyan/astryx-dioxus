// Runs in the real browser against the production module graph. Expected
// winners come from the declared fixture leaves, not the implementation scan.
export function orderingCases(Controller, Copy) {
  const permutations = values => values.length === 0 ? [[]] : values.flatMap((value, i) =>
    permutations(values.filter((_, index) => index !== i)).map(rest => [value, ...rest]));
  const host = document.createElement('div');
  host.innerHTML = '<div data-order="ancestor"><div data-order="middle"><div data-order="child"></div></div></div><div data-order="peer"></div>';
  document.body.append(host);
  const element = name => host.querySelector(`[data-order="${name}"]`);
  const results = [];
  const press = () => {
    const event = new KeyboardEvent('keydown', {key:'Escape', bubbles:true, cancelable:true});
    document.body.dispatchEvent(event);
    return event.defaultPrevented;
  };
  try {
    const orders = permutations(['child', 'peer', 'ancestor']);
    for (const order of orders) {
      for (const replacementOrder of orders) {
        const calls = [];
        const layers = Object.fromEntries(order.map((name, i) => {
          const Type = i % 2 === 0 ? Controller : Copy;
          const controller = new Type({getContainer: () => element(name), onDismiss: () => calls.push(name)});
          controller.setOptions(true, 0);
          return [name, controller];
        }));
        try {
          // Deliberately reorder the backing entries while all active-cycle
          // identities remain live. Sequence priority must remain unchanged.
          for (const name of replacementOrder) layers[name].setOptions(true, 0, 'close', true, {});
          const claimed = press();
          results.push({kind:'active-permutation', order, replacementOrder, claimed, calls:[...calls],
            expected:order.filter(name => name !== 'ancestor').at(-1)});
          calls.length = 0;
          // Reopening the oldest eligible leaf gives it a genuinely fresh
          // activation. Its ancestor remains ineligible despite a later seq.
          const reopened = order.find(name => name !== 'ancestor');
          layers[reopened].setOptions(false, 0);
          layers[reopened].setOptions(true, 0);
          const reopenClaimed = press();
          results.push({kind:'fresh-cycle', order, replacementOrder, claimed:reopenClaimed,
            calls:[...calls], expected:reopened});
        } finally {
          Object.values(layers).forEach(layer => layer.dispose());
        }
      }
    }
    for (const order of permutations(['child', 'middle', 'peer', 'ancestor'])) {
      const calls = [];
      const layers = order.map(name => {
        const controller = new Controller({getContainer: () => element(name), onDismiss: () => calls.push(name)});
        controller.setOptions(true, 0);
        return controller;
      });
      try {
        results.push({kind:'deep-chain', order, claimed:press(), calls:[...calls],
          expected:order.filter(name => name === 'child' || name === 'peer').at(-1)});
      } finally {
        layers.forEach(layer => layer.dispose());
      }
    }
    const fixtures = [
      {name:'logical-depth-before-containment', expected:'ancestor', depths:{child:1, peer:0, ancestor:2}},
      {name:'highest-depth-leaves-only', expected:'child', depths:{child:2, peer:1, ancestor:1}},
      {name:'absent-child-does-not-exclude-parent', expected:'ancestor', absent:'child'},
      {name:'disabled-child-does-not-exclude-parent', expected:'ancestor', disabled:'child'},
      {name:'identical-containers-remain-eligible', expected:'ancestor', sameContainer:true},
      {name:'null-containers-use-active-sequence', expected:'ancestor', nullContainers:true},
    ];
    for (const fixture of fixtures) {
      const calls = [];
      const layers = ['child','peer','ancestor'].map(name => {
        const controller = new Copy({
          getContainer: () => fixture.nullContainers ? null : element(fixture.sameContainer ? 'ancestor' : name),
          isPresent: () => fixture.absent !== name,
          onDismiss: () => calls.push(name),
        });
        controller.setOptions(true, fixture.depths?.[name] ?? 0, 'close', fixture.disabled !== name);
        return controller;
      });
      try {
        results.push({kind:fixture.name, claimed:press(), calls:[...calls], expected:fixture.expected});
      } finally {
        layers.forEach(layer => layer.dispose());
      }
    }
  } finally {
    host.remove();
  }
  return results;
}
