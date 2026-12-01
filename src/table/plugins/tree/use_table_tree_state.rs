use std::collections::{HashMap, HashSet};
use std::fmt;
use std::rc::Rc;

use dioxus::prelude::*;

use super::{
    TableTreeExpandAllControl, TableTreeExpansion, TableTreeIndent, TableTreeRowMeta,
    UseTableTreeDataConfig,
};
use crate::table::TableDataRow;

/// Named ID properties exposed by a row type, since Rust has no field reflection.
pub trait TableTreeIdProperties {
    /// Return the property's string ID, converting numeric IDs to strings.
    fn tree_id_property(&self, name: &str) -> Option<String>;
}

/// Nested row properties exposed by a row type.
pub trait TableTreeChildren {
    /// Return the named child group, or an empty slice for an absent group.
    fn tree_children(&self, name: &str) -> &[Self]
    where
        Self: Sized;
}

type IdAccessor<T> = Box<dyn Fn(&T) -> Option<String>>;

/// A named property or function that resolves a stable, unique row ID.
pub struct TableTreeIdKey<T>(IdAccessor<T>);

impl<T> TableTreeIdKey<T> {
    /// Resolve an ID from a string or numeric property exposed by the row type.
    pub fn property(name: impl Into<String>) -> Self
    where
        T: TableTreeIdProperties,
    {
        let name = name.into();
        Self(Box::new(move |item| item.tree_id_property(&name)))
    }

    /// Derive an ID from a function returning a string or number.
    pub fn function<I: ToString>(get: impl Fn(&T) -> I + 'static) -> Self {
        Self(Box::new(move |item| Some(get(item).to_string())))
    }
}

/// Expansion IDs are normalized strings, including IDs derived from numbers.
pub type TableTreeExpandedIds = Rc<HashSet<String>>;

/// Choose whether the hook or its caller owns the current expansion.
pub enum TableTreeOwnership {
    /// Maintain local state, with an optional notification for lazy loading or other effects.
    Uncontrolled {
        /// Initial set, read only on mount.
        default_expanded_ids: TableTreeExpandedIds,
        /// Receive the next set after a local change.
        on_expanded_ids_change: Option<EventHandler<TableTreeExpandedIds>>,
    },
    /// Render only the expansion supplied by the caller.
    Controlled {
        /// Current caller-owned set. There is no uncontrolled default in this mode.
        expanded_ids: TableTreeExpandedIds,
        /// Receive the requested next set; only the caller can apply it.
        on_expanded_ids_change: EventHandler<TableTreeExpandedIds>,
    },
}

impl TableTreeOwnership {
    /// Seed local expansion from any iterable of IDs.
    pub fn uncontrolled(
        ids: impl IntoIterator<Item = impl Into<String>>,
        on_expanded_ids_change: Option<EventHandler<TableTreeExpandedIds>>,
    ) -> Self {
        Self::Uncontrolled {
            default_expanded_ids: Rc::new(ids.into_iter().map(Into::into).collect()),
            on_expanded_ids_change,
        }
    }
}

/// Reorder a sibling group without adding or dropping rows.
/// This accepts the same data shape as `UseTableSortableStateResult::apply_sort`.
pub type TableTreeSiblingSorter<'a, T> = Box<dyn Fn(Rc<[T]>) -> Rc<[T]> + 'a>;

/// Inputs that determine the visible rows of a nested table.
pub struct UseTableTreeStateConfig<'a, T> {
    /// Nested roots in source order.
    pub data: &'a [T],
    /// ID accessor. Use the same resolved ID when constructing each `TableDataRow`.
    pub id_key: TableTreeIdKey<T>,
    /// Child property to read, defaulting to `children`.
    pub children_key: &'a str,
    /// Ownership and change notification; defaults to locally controlled, collapsed rows.
    pub ownership: TableTreeOwnership,
    /// Override whether a row can expand, including before its children are loaded.
    pub is_item_expandable: Option<&'a dyn Fn(&T) -> bool>,
    /// Optional sort applied separately to roots and each visible sibling group.
    pub sort_siblings: Option<TableTreeSiblingSorter<'a, T>>,
    /// Indent step forwarded to the tree plugin; defaults to spacing-4.
    pub indent: TableTreeIndent,
    /// Column carrying the affordance. `None` uses the plugin's first data column.
    pub tree_column_key: Option<String>,
}

impl<'a, T> UseTableTreeStateConfig<'a, T> {
    /// Start with the default child property and all rows collapsed.
    pub fn new(data: &'a [T], id_key: TableTreeIdKey<T>) -> Self {
        Self {
            data,
            id_key,
            children_key: "children",
            ownership: TableTreeOwnership::uncontrolled(std::iter::empty::<String>(), None),
            is_item_expandable: None,
            sort_siblings: None,
            indent: TableTreeIndent::default(),
            tree_column_key: None,
        }
    }

    fn children(&self, item: &'a T) -> &'a [T]
    where
        T: TableTreeChildren,
    {
        item.tree_children(self.children_key)
    }

    fn is_expandable(&self, item: &T, children: &[T]) -> bool {
        self.is_item_expandable
            .map_or(!children.is_empty(), |predicate| predicate(item))
    }
}

/// A row identity cannot be used to key the visible table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InvalidTableTreeData {
    /// The ID property was unavailable or the resolved ID was blank.
    MissingId,
    /// More than one row resolves to the same ID, including in collapsed branches.
    DuplicateId,
}

impl fmt::Display for InvalidTableTreeData {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingId => f.write_str("Table tree rows require a nonblank ID"),
            Self::DuplicateId => f.write_str("Table tree row IDs must be unique across branches"),
        }
    }
}

impl std::error::Error for InvalidTableTreeData {}

/// Current visible data and commands for a nested table.
pub struct UseTableTreeStateResult<T> {
    /// Depth-first visible rows. Render only these rows: collapsing unmounts descendants.
    /// Lift any cell-local state that must survive a collapse.
    pub visible_data: Vec<T>,
    /// Pass to `use_table_tree_data` after any optional presentation customization.
    pub tree_config: UseTableTreeDataConfig,
    /// The current expanded IDs, including remembered expansion in hidden branches.
    pub expanded_ids: TableTreeExpandedIds,
    /// Aggregate state across all expandable rows, including hidden descendants.
    pub is_all_expanded: TableTreeExpansion,
    /// Request expansion of all expandable rows, including unloaded parents.
    pub expand_all: EventHandler<()>,
    /// Request collapse of all rows and clear all remembered IDs.
    pub collapse_all: EventHandler<()>,
}

impl<T> UseTableTreeStateResult<T> {
    /// Enable the optional tree header control by assigning this to `tree_config.expand_all_control`.
    pub fn expand_all_control(&self) -> TableTreeExpandAllControl {
        TableTreeExpandAllControl {
            is_all_expanded: self.is_all_expanded,
            on_expand_all: self.expand_all,
            on_collapse_all: self.collapse_all,
        }
    }
}

/// Manage expansion and flatten nested rows outside Table's rendering pipeline.
/// A flat data set without expandable overrides produces an inactive tree plugin.
pub fn use_table_tree_state<T: Clone + TableTreeChildren>(
    config: UseTableTreeStateConfig<'_, T>,
) -> Result<UseTableTreeStateResult<T>, InvalidTableTreeData> {
    let mut local = use_signal(|| match &config.ownership {
        TableTreeOwnership::Uncontrolled {
            default_expanded_ids,
            ..
        } => Rc::clone(default_expanded_ids),
        TableTreeOwnership::Controlled { .. } => Rc::default(),
    });
    let (controlled, on_change) = match &config.ownership {
        TableTreeOwnership::Uncontrolled {
            on_expanded_ids_change,
            ..
        } => (None, *on_expanded_ids_change),
        TableTreeOwnership::Controlled {
            expanded_ids,
            on_expanded_ids_change,
        } => (Some(Rc::clone(expanded_ids)), Some(*on_expanded_ids_change)),
    };
    let expanded_ids = controlled
        .clone()
        .unwrap_or_else(|| Rc::clone(&local.read()));
    // Register callbacks even when data is invalid so a later valid render keeps hook order.
    let expandable = collect_expandable(&config).map(Rc::new);
    let known_expandable = expandable.as_ref().ok().cloned();
    let update = use_callback(move |action: ExpansionAction| {
        let Some(expandable) = &known_expandable else {
            return;
        };
        let current = controlled
            .clone()
            .unwrap_or_else(|| Rc::clone(&local.peek()));
        let next = match action {
            ExpansionAction::Toggle(id) if expandable.contains(&id) => {
                let mut next = (*current).clone();
                if !next.remove(&id) {
                    next.insert(id);
                }
                Rc::new(next)
            }
            ExpansionAction::Toggle(_) => return,
            ExpansionAction::ExpandAll => Rc::clone(expandable),
            ExpansionAction::CollapseAll => Rc::default(),
        };
        if controlled.is_none() {
            local.set(Rc::clone(&next));
        }
        if let Some(on_change) = on_change {
            on_change.call(next);
        }
    });
    let toggle =
        use_callback(move |row: TableDataRow| update.call(ExpansionAction::Toggle(row.id)));
    let expand_all = use_callback(move |()| update.call(ExpansionAction::ExpandAll));
    let collapse_all = use_callback(move |()| update.call(ExpansionAction::CollapseAll));

    let expandable = expandable?;
    let is_all_expanded = if expandable.is_disjoint(&expanded_ids) {
        TableTreeExpansion::None
    } else if expandable.is_subset(&expanded_ids) {
        TableTreeExpansion::All
    } else {
        TableTreeExpansion::Indeterminate
    };
    let mut visible = VisibleRows::default();
    visible.append(&config, config.data, 0, &expanded_ids, &expandable);
    let meta = visible.meta;
    let mut tree_config = UseTableTreeDataConfig::new(
        move |row| meta.get(&row.id).cloned(),
        toggle,
        !expandable.is_empty(),
    );
    tree_config.indent = config.indent;
    tree_config.tree_column_key = config.tree_column_key;
    Ok(UseTableTreeStateResult {
        visible_data: visible.rows,
        tree_config,
        expanded_ids,
        is_all_expanded,
        expand_all,
        collapse_all,
    })
}

enum ExpansionAction {
    Toggle(String),
    ExpandAll,
    CollapseAll,
}

fn collect_expandable<T: TableTreeChildren>(
    config: &UseTableTreeStateConfig<'_, T>,
) -> Result<HashSet<String>, InvalidTableTreeData> {
    let mut seen = HashSet::new();
    let mut expandable = HashSet::new();
    let mut groups = vec![config.data.iter()];
    while let Some(group) = groups.last_mut() {
        let Some(item) = group.next() else {
            groups.pop();
            continue;
        };
        let id = (config.id_key.0)(item)
            .filter(|id| !id.trim().is_empty())
            .ok_or(InvalidTableTreeData::MissingId)?;
        if !seen.insert(id.clone()) {
            return Err(InvalidTableTreeData::DuplicateId);
        }
        let children = config.children(item);
        if config.is_expandable(item, children) {
            expandable.insert(id);
        }
        if !children.is_empty() {
            groups.push(children.iter());
        }
    }
    Ok(expandable)
}

struct VisibleRows<T> {
    rows: Vec<T>,
    meta: HashMap<String, TableTreeRowMeta>,
}

impl<T> Default for VisibleRows<T> {
    fn default() -> Self {
        Self {
            rows: Vec::new(),
            meta: HashMap::new(),
        }
    }
}

impl<T: Clone + TableTreeChildren> VisibleRows<T> {
    fn append(
        &mut self,
        config: &UseTableTreeStateConfig<'_, T>,
        items: &[T],
        level: usize,
        expanded: &HashSet<String>,
        expandable: &HashSet<String>,
    ) {
        let sorted = config.sort_siblings.as_ref().map(|sort| sort(items.into()));
        for item in sorted.as_deref().unwrap_or(items) {
            let Some(id) = (config.id_key.0)(item) else {
                continue;
            };
            let has_children = expandable.contains(&id);
            let is_expanded = has_children && expanded.contains(&id);
            self.meta.insert(
                id.clone(),
                TableTreeRowMeta {
                    id,
                    level,
                    has_children,
                    is_expanded,
                },
            );
            self.rows.push(item.clone());
            if is_expanded {
                let children = item.tree_children(config.children_key);
                if !children.is_empty() {
                    self.append(config, children, level + 1, expanded, expandable);
                }
            }
        }
    }
}
