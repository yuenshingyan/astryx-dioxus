use std::num::NonZeroUsize;

#[path = "../src/hooks/use_grid_focus/navigation.rs"]
mod navigation;

use navigation::{Direction, Navigation, Search, caret_owns_key, clamped_index, for_key};

fn navigate(key: &str, current: usize, is_rtl: bool, is_whole_grid: bool) -> Option<Navigation> {
    for_key(
        key,
        current,
        8,
        NonZeroUsize::new(3).unwrap(),
        is_rtl,
        is_whole_grid,
    )
}

#[test]
fn vertical_search_skips_rejected_positions_without_changing_column() {
    let Some(Navigation::Arrow { search, column }) = navigate("ArrowDown", 1, false, false) else {
        panic!("expected vertical navigation");
    };
    assert_eq!(column, 1);
    assert_eq!(search.offset, 3);
    assert!(!search.direction.is_before());
    assert_eq!(search.indices().find(|&index| index != 4), Some(7));
}

#[test]
fn logical_horizontal_arrows_cross_rows_and_report_wrapped_boundary_columns() {
    let Some(Navigation::Arrow { search, column }) = navigate("ArrowLeft", 3, true, false) else {
        panic!("expected inline navigation");
    };
    assert_eq!(column, 1);
    assert_eq!(search.indices().collect::<Vec<_>>(), [4, 5, 6, 7]);

    let Some(Navigation::Arrow { search, column }) = navigate("ArrowRight", 0, true, false) else {
        panic!("expected inline navigation");
    };
    assert_eq!(column, 2);
    assert_eq!(search.offset, 1);
    assert!(search.direction.is_before());
    assert_eq!(search.indices().next(), None);
}

#[test]
fn home_and_end_search_only_the_current_row_unless_modified() {
    for (key, is_whole_grid, expected) in [
        ("Home", false, vec![6, 7]),
        ("End", false, vec![7, 6]),
        ("Home", true, vec![0, 1, 2, 3, 4, 5, 6, 7]),
        ("End", true, vec![7, 6, 5, 4, 3, 2, 1, 0]),
    ] {
        let Some(Navigation::Edge(search)) = navigate(key, 7, false, is_whole_grid) else {
            panic!("expected grid edge navigation for {key}");
        };
        assert_eq!(search.indices().collect::<Vec<_>>(), expected);
    }
    assert!(matches!(
        navigate("PageUp", 7, false, false),
        Some(Navigation::Page)
    ));
    assert!(matches!(
        navigate("PageDown", 7, false, true),
        Some(Navigation::Page)
    ));
    assert!(navigate("Enter", 7, false, false).is_none());
}

#[test]
fn caret_guard_preserves_selection_and_rtl_utf16_movement() {
    let value = "🙂a";
    assert!(caret_owns_key(
        "ArrowRight",
        Some(2),
        Some(2),
        value,
        false,
        false
    ));
    assert!(!caret_owns_key(
        "ArrowRight",
        Some(3),
        Some(3),
        value,
        false,
        false
    ));
    assert!(caret_owns_key(
        "ArrowLeft",
        Some(0),
        Some(0),
        value,
        false,
        true
    ));
    assert!(!caret_owns_key(
        "ArrowRight",
        Some(0),
        Some(0),
        value,
        false,
        true
    ));
    assert!(caret_owns_key("Home", Some(0), Some(0), value, true, false));
    assert!(caret_owns_key("End", Some(0), Some(3), value, false, false));
    assert!(caret_owns_key("ArrowDown", None, None, value, false, false));
}

#[test]
fn imperative_index_handles_extremes_and_empty_grids() {
    let start = clamped_index(i32::MIN, 4);
    assert_eq!(
        Search::from(start, Direction::After, 4)
            .indices()
            .collect::<Vec<_>>(),
        [0, 1, 2, 3]
    );
    let start = clamped_index(i32::MAX, 4);
    assert_eq!(
        Search::from(start, Direction::After, 4)
            .indices()
            .collect::<Vec<_>>(),
        [3]
    );
    assert_eq!(
        Search::from(start, Direction::Before, 4)
            .indices()
            .collect::<Vec<_>>(),
        [3, 2, 1, 0]
    );
    assert_eq!(
        Search::from(clamped_index(0, 0), Direction::After, 0)
            .indices()
            .next(),
        None
    );
}
