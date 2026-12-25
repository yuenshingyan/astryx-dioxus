use std::num::NonZeroUsize;

#[derive(Clone, Copy)]
pub(super) enum Direction {
    Before,
    After,
}

impl Direction {
    pub(super) fn advance(self, index: usize, offset: usize) -> Option<usize> {
        match self {
            Self::Before => index.checked_sub(offset),
            Self::After => index.checked_add(offset),
        }
    }

    pub(super) fn is_before(self) -> bool {
        matches!(self, Self::Before)
    }
}

pub(super) fn inline_direction(key: &str, is_rtl: bool) -> Direction {
    if (key == "ArrowLeft") != is_rtl {
        Direction::Before
    } else {
        Direction::After
    }
}

pub(super) fn caret_owns_key(
    key: &str,
    start: Option<u32>,
    end: Option<u32>,
    value: &str,
    is_shifted: bool,
    is_rtl: bool,
) -> bool {
    let Some(start) = start else {
        return true;
    };
    if is_shifted || Some(start) != end {
        return true;
    }
    // DOM caret positions are measured in UTF-16 code units.
    let is_before_end = (start as usize) < value.encode_utf16().count();
    match key {
        "ArrowUp" | "Home" => start > 0,
        "ArrowDown" | "End" => is_before_end,
        "ArrowLeft" | "ArrowRight" if inline_direction(key, is_rtl).is_before() => start > 0,
        "ArrowLeft" | "ArrowRight" => is_before_end,
        _ => false,
    }
}

pub(super) struct Search {
    pub(super) start: Option<usize>,
    pub(super) direction: Direction,
    pub(super) offset: usize,
    pub(super) min: usize,
    pub(super) end: usize,
}

impl Search {
    pub(super) fn from(start: Option<usize>, direction: Direction, len: usize) -> Self {
        Self {
            start,
            direction,
            offset: 1,
            min: 0,
            end: len,
        }
    }

    pub(super) fn indices(self) -> impl Iterator<Item = usize> {
        std::iter::successors(self.start, move |&index| {
            self.direction.advance(index, self.offset)
        })
        .take_while(move |&index| (self.min..self.end).contains(&index))
    }
}

pub(super) enum Navigation {
    Arrow { search: Search, column: usize },
    Edge(Search),
    Page,
}

pub(super) fn clamped_index(index: i32, len: usize) -> Option<usize> {
    Some(usize::try_from(index).unwrap_or(0).min(len.checked_sub(1)?))
}

pub(super) fn for_key(
    key: &str,
    current: usize,
    len: usize,
    columns: NonZeroUsize,
    is_rtl: bool,
    is_whole_grid: bool,
) -> Option<Navigation> {
    let columns = columns.get();
    let column = current % columns;
    let (direction, offset, destination) = match key {
        "ArrowLeft" | "ArrowRight" => {
            let direction = inline_direction(key, is_rtl);
            let destination = match direction {
                Direction::Before if column == 0 => columns - 1,
                Direction::Before => column - 1,
                Direction::After if column == columns - 1 => 0,
                Direction::After => column + 1,
            };
            (direction, 1, destination)
        }
        "ArrowUp" => (Direction::Before, columns, column),
        "ArrowDown" => (Direction::After, columns, column),
        "Home" | "End" => {
            let (min, end) = if is_whole_grid {
                (0, len)
            } else {
                let min = current - column;
                (min, min.saturating_add(columns).min(len))
            };
            let (start, direction) = if key == "Home" {
                (Some(min), Direction::After)
            } else {
                (end.checked_sub(1), Direction::Before)
            };
            return Some(Navigation::Edge(Search {
                direction,
                start,
                offset: 1,
                min,
                end,
            }));
        }
        "PageUp" | "PageDown" => return Some(Navigation::Page),
        _ => return None,
    };
    Some(Navigation::Arrow {
        search: Search {
            start: direction.advance(current, offset),
            direction,
            offset,
            min: 0,
            end: len,
        },
        column: destination,
    })
}
