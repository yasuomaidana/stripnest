//! Optional, timed Sparrow search. Save accepted integer placements for exact replay.
#![forbid(unsafe_code)]

use anyhow::{Result, ensure};
use jagua_rs::io::{
    ext_repr::{
        ExtLayout, ExtOrientation, ExtPlacedItem, ExtRotation, ExtSPolygon, ExtShape,
        ExtTransformation,
    },
    import::Importer,
};
use jagua_rs::probs::spp::{
    entities::SPProblem,
    io::{
        export,
        ext_repr::{ExtItem, ExtSPInstance, ExtSPSolution},
        import_instance, import_solution,
    },
};
use rand::{SeedableRng, rngs::Xoshiro256PlusPlus};
use sparrow::{
    config::DEFAULT_SPARROW_CONFIG,
    optimizer::optimize,
    util::{listener::DummySolListener, terminator::BasicTerminator},
};
use std::time::Duration;
use stripnest::{
    Clearance, PackOptions, Packing, Point, PolygonItem, pack_polygons, validate_polygon_layout,
};

/// Sparrow can build its own layout or start from the integer baseline.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Start {
    Cold,
    Warm,
}

/// A baseline is always available after successful integer packing.
#[derive(Debug)]
pub struct Outcome<K> {
    pub packing: Packing<K>,
    /// Actual start mode. A warm start rejected by jagua falls back to cold.
    pub start: Option<Start>,
    pub improved: bool,
    /// An import, construction or validation error left the baseline in use.
    pub fallback: Option<anyhow::Error>,
}

/// Try to shorten the baseline. The time budget covers exploration and compression,
/// excluding integer packing, import, initial construction and final validation.
/// The seed controls Sparrow's RNG, not the clock. Only the baseline has round replay.
pub fn pack<K: Clone>(
    width: i64,
    items: &[PolygonItem<'_, K>],
    c: Clearance,
    baseline: PackOptions,
    start: Start,
    seed: u64,
    budget: Duration,
) -> Result<Outcome<K>, stripnest::PackError> {
    let packing = pack_polygons(width, items, c, baseline)?;
    let mut result = Outcome {
        packing,
        start: None,
        improved: false,
        fallback: None,
    };
    if items.len() < 2 || budget.is_zero() {
        return Ok(result);
    }
    let attempt = (|| -> Result<()> {
        let geometry = Geometry::new(width, items, c, result.packing.strip_length)?;
        let mut cfg = DEFAULT_SPARROW_CONFIG;
        cfg.expl_cfg.time_limit = budget - budget / 5;
        cfg.cmpr_cfg.time_limit = budget / 5;
        ensure!(
            jagua_rs::Instant::now().checked_add(budget).is_some(),
            "time limit exceeds clock range"
        );
        let importer = Importer::new(cfg.cde_config, None, None);
        let instance = import_instance(&importer, &geometry.input)?;
        let initial = if start == Start::Warm {
            let initial = import_solution(&instance, &geometry.encode(&result.packing))?;
            let mut check = SPProblem::new(instance.clone())?;
            check.restore(&initial);
            check.layout().is_collision_free().then_some(initial)
        } else {
            None
        };
        result.start = Some(if initial.is_some() {
            Start::Warm
        } else {
            Start::Cold
        });
        let epoch = jagua_rs::Instant::now();
        let solution = optimize(
            instance,
            Xoshiro256PlusPlus::seed_from_u64(seed),
            &mut DummySolListener,
            &mut BasicTerminator::new(),
            &cfg.expl_cfg,
            &cfg.cmpr_cfg,
            initial.as_ref(),
        )?;
        let poses = geometry.decode(export(&solution, epoch))?;
        let candidate = validate_polygon_layout(width, items, c, &poses)?
            .ok_or_else(|| anyhow::anyhow!("rounded layout violates the original constraints"))?;
        if candidate.strip_length < result.packing.strip_length {
            result.packing = candidate;
            result.improved = true;
        }
        Ok(())
    })();
    result.fallback = attempt.err();
    Ok(result)
}

// jagua grows along X and stripnest along Y. Swap axes in both input and output.
// A counterclockwise quarter turn becomes 270 degrees in the swapped frame.
struct Geometry {
    input: ExtSPInstance,
    heights: Vec<i64>,
    c: Clearance,
    pad: f32,
}
impl Geometry {
    fn new<K>(width: i64, items: &[PolygonItem<'_, K>], c: Clearance, length: i64) -> Result<Self> {
        // The validated baseline bounds local coordinates. Keep fractional slack
        // for contacts and reject scales where f32 would erase whole units.
        ensure!(
            width.max(length).max(c.item) <= (1 << 22),
            "outside solver coordinate range"
        );
        let mut heights = Vec::new();
        let mut shapes = Vec::new();
        for (id, item) in items.iter().enumerate() {
            let x = item.contour.iter().map(|p| p.0).min().unwrap();
            let y = item.contour.iter().map(|p| p.1).min().unwrap();
            heights.push(item.contour.iter().map(|p| p.1 - y).max().unwrap());
            let points = item
                .contour
                .iter()
                .map(|p| ((p.1 - y) as f32, (p.0 - x) as f32))
                .collect();
            shapes.push(ExtItem {
                demand: 1,
                base: jagua_rs::io::ext_repr::ExtItem {
                    id: id as u64,
                    min_quality: None,
                    shape: ExtShape::SimplePolygon(ExtSPolygon(points)),
                    orientation: ExtOrientation {
                        reflection_axes: vec![],
                        rotation: ExtRotation::Discrete {
                            angles: if item.may_turn {
                                vec![0., 270.]
                            } else {
                                vec![0.]
                            },
                        },
                    },
                },
            });
        }
        // jagua insets the container and expands each item by half the gap.
        // Slightly relax tangencies for proposal generation only.
        let pad = c.item as f32 + 0.125;
        let input = ExtSPInstance {
            name: "strip".into(),
            items: shapes,
            strip_height: (width - 2 * c.edge) as f32 + 2. * pad,
            min_item_separation: (c.item as f32 - 0.125).max(0.),
        };
        Ok(Self {
            input,
            heights,
            c,
            pad,
        })
    }

    fn encode<K>(&self, base: &Packing<K>) -> ExtSPSolution {
        let placed_items = base
            .placements
            .iter()
            .enumerate()
            .map(|(id, p)| {
                let offset = if p.turned { self.heights[id] } else { 0 };
                ExtPlacedItem {
                    item_id: id as u64,
                    transformation: ExtTransformation {
                        reflected: false,
                        rotation: if p.turned { 270. } else { 0. },
                        translation: (
                            (p.y - self.c.end) as f32 + self.pad,
                            (p.x - self.c.edge + offset) as f32 + self.pad,
                        ),
                    },
                }
            })
            .collect();
        ExtSPSolution {
            strip_width: (base.strip_length - 2 * self.c.end) as f32 + 2. * self.pad,
            layout: ExtLayout {
                container_id: 0,
                placed_items,
                density: 0.,
            },
            density: 0.,
            run_time_sec: 0,
        }
    }

    fn decode(&self, solution: ExtSPSolution) -> Result<Vec<(Point, bool)>> {
        let mut poses = vec![None; self.heights.len()];
        for item in solution.layout.placed_items {
            let id = usize::try_from(item.item_id)?;
            ensure!(
                id < poses.len() && poses[id].is_none(),
                "unexpected or duplicate item ID"
            );
            let t = item.transformation;
            let (u, v) = t.translation;
            ensure!(
                !t.reflected && u.is_finite() && v.is_finite(),
                "invalid solver transform"
            );
            let angle = t.rotation.rem_euclid(360.);
            let turned = (angle - 270.).abs() < 0.001;
            ensure!(
                turned || angle < 0.001 || angle > 359.999,
                "unsupported rotation"
            );
            let x = (v - self.pad).round() as i64;
            let y = (u - self.pad).round() as i64;
            let offset = if turned { self.heights[id] } else { 0 };
            let x = x
                .checked_sub(offset)
                .and_then(|v| v.checked_add(self.c.edge))
                .ok_or(stripnest::PackError::Overflow)?;
            let y = y
                .checked_add(self.c.end)
                .ok_or(stripnest::PackError::Overflow)?;
            poses[id] = Some(((x, y), turned));
        }
        poses
            .into_iter()
            .map(|p| p.ok_or_else(|| anyhow::anyhow!("missing item")))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const C: Clearance = Clearance {
        item: 3,
        edge: 7,
        end: 5,
    };
    const L: &[Point] = &[(-7, -3), (53, -3), (53, 17), (13, 17), (13, 57), (-7, 57)];
    const WIDE: &[Point] = &[(0, 0), (110, 0), (110, 35), (0, 35)];
    #[test]
    fn round_trip_and_bad_ids() {
        let items = [
            PolygonItem::new("same", L),
            PolygonItem::new("same", WIDE).with_may_turn(true),
        ];
        let base = pack_polygons(114, &items, C, PackOptions::rounds(0)).unwrap();
        let geom = Geometry::new(114, &items, C, base.strip_length).unwrap();
        let mut solution = geom.encode(&base);
        solution.layout.placed_items.reverse();
        let poses = geom.decode(solution.clone()).unwrap();
        assert_eq!(
            validate_polygon_layout(114, &items, C, &poses)
                .unwrap()
                .unwrap(),
            base
        );
        solution.layout.placed_items[1].item_id = 1;
        assert!(geom.decode(solution).is_err());
    }

    #[test]
    fn runs_both_solvers() {
        let items = [
            PolygonItem::new(1, L),
            PolygonItem::new(1, WIDE).with_may_turn(true),
        ];
        for start in [Start::Warm, Start::Cold] {
            let result = pack(
                114,
                &items,
                C,
                PackOptions::rounds(0),
                start,
                42,
                Duration::from_millis(50),
            )
            .unwrap();
            eprintln!("{start:?}: {result:?}");
            assert_eq!(result.start, Some(start));
            assert!(result.fallback.is_none(), "{:?}", result.fallback);
            assert!(result.packing.strip_length <= 183);
            assert!(result.packing.placements[1].turned);
        }
    }

    #[test]
    fn preserves_baseline_outside_float_range() {
        let items = [PolygonItem::new(0, L); 2];
        let result = pack(
            1 << 24,
            &items,
            C,
            PackOptions::rounds(0),
            Start::Warm,
            42,
            Duration::from_millis(5),
        )
        .unwrap();
        assert!(result.fallback.is_some());
        assert_eq!(result.packing.strip_length, 70);
    }
}

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct Readme;
