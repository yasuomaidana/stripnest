//! Generated inputs for the property tests.

use proptest::prelude::*;
use stripnest::{Clearance, Item};

/// Strip width, items and clearances.
pub type Input<K> = (i64, Vec<Item<K>>, Clearance);

/// A feasible input: at least one side of every item fits the usable width, and an item that needs
/// the turn may turn. `unit` scales all lengths, up to sizes far beyond 32 bits.
pub fn feasible_input() -> impl Strategy<Value = Input<usize>> {
    let distances = (0_i64..=20, 0_i64..=20, 0_i64..=20);
    let unit = prop_oneof![Just(1_i64), Just(1_000), Just(1_000_000_007)];
    (1_i64..=300, distances, unit).prop_flat_map(|(usable, (item, edge, end), unit)| {
        let clearance = Clearance {
            item: item * unit,
            edge: edge * unit,
            end: end * unit,
        };
        let sides = (1..=usable, 1_i64..=400, any::<bool>(), any::<bool>());
        let items = prop::collection::vec(sides, 0..40).prop_map(move |list| {
            let item = |(key, (fitting, other, swap, may_turn))| {
                if swap && (may_turn || other <= usable) {
                    Item::new(key, other * unit, fitting * unit).with_may_turn(may_turn)
                } else {
                    Item::new(key, fitting * unit, other * unit).with_may_turn(may_turn)
                }
            };
            list.into_iter().enumerate().map(item).collect()
        });
        (Just((usable + 2 * edge) * unit), items, Just(clearance))
    })
}

/// A few items with sides and clearances from the whole range of `i64`, mostly invalid.
pub fn any_input() -> impl Strategy<Value = Input<()>> {
    let item = (any::<i64>(), any::<i64>(), any::<bool>())
        .prop_map(|(width, height, turn)| Item::new((), width, height).with_may_turn(turn));
    let clearance =
        any::<(i64, i64, i64)>().prop_map(|(item, edge, end)| Clearance { item, edge, end });
    (any::<i64>(), prop::collection::vec(item, 0..6), clearance)
}
