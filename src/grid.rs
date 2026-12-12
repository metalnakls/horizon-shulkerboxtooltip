pub(crate) const WIDTH: usize = 9;
pub(crate) const SLOTS: usize = WIDTH * 3;
pub(crate) const CELL: f32 = 18.0;
pub(crate) const BORDER: f32 = 3.0;

pub(crate) fn mode(always: bool, shift: bool, alt: bool, swap: bool) -> Option<bool> {
    (always || shift).then_some(alt != swap)
}

pub(crate) struct Cell<T> {
    pub(crate) item: T,
    pub(crate) count: u64,
}

// Full mode retains empty slots. Compact mode groups matching components
// without serializing them and keeps the first slot first for equal totals.
pub(crate) fn layout<T>(
    slots: Vec<Option<Cell<T>>>,
    full: bool,
    same: impl Fn(&T, &T) -> bool,
) -> Vec<Option<Cell<T>>> {
    if full {
        return slots;
    }
    let mut groups: Vec<Cell<T>> = Vec::new();
    for cell in slots.into_iter().flatten() {
        if let Some(group) = groups.iter_mut().find(|g| same(&g.item, &cell.item)) {
            group.count += cell.count;
        } else {
            groups.push(cell);
        }
    }
    groups.sort_by_key(|g| std::cmp::Reverse(g.count));
    groups.into_iter().map(Some).collect()
}

pub(crate) fn size(len: usize) -> [f32; 2] {
    [len.min(WIDTH), len.div_ceil(WIDTH)].map(|n| n as f32 * CELL + 2.0 * BORDER)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preview_keys_match_default_and_swapped_modes() {
        assert_eq!(mode(false, false, true, false), None);
        assert_eq!(mode(false, true, false, false), Some(false));
        assert_eq!(mode(false, true, true, false), Some(true));
        assert_eq!(mode(true, false, false, true), Some(true));
    }

    #[test]
    fn full_preview_keeps_the_last_slot() {
        let mut cells: Vec<_> = (0..SLOTS).map(|_| None).collect();
        cells[26] = Some(Cell { item: "bow", count: 1 });
        let result = layout(cells, true, PartialEq::eq);
        assert_eq!(result[26].as_ref().unwrap().item, "bow");
        assert!(result[0].is_none());
        assert_eq!(size(result.len()), [168.0, 60.0]);
    }

    #[test]
    fn compact_preview_merges_matching_stacks_and_orders_ties_by_slot() {
        let item = |name, count| Some(Cell { item: name, count });
        let cells = vec![item("red", 5), None, item("blue", 4), item("blue", 2), item("gold", 5)];
        let groups = layout(cells, false, PartialEq::eq);
        assert_eq!(size(groups.len()), [60.0, 24.0]);
        let result: Vec<_> = groups.into_iter().flatten().map(|g| (g.item, g.count)).collect();
        assert_eq!(result, [("blue", 6), ("red", 5), ("gold", 5)]);
    }
}
