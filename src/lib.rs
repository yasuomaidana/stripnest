//! Deterministic strip packing: places rectangles or simple polygons on a strip of fixed width and keeps the strip
//! short.
//!
//! - [`pack_polygons`] nests artwork footprints, with optional knife paths via [`PolygonItem::place_path`].
//! - [`pack_rectangles`] searches for a short strip until a round limit or a time limit.
//! - [`shelf_rectangles`] places the rectangles row by row, tallest first. It is fast, and the
//!   search is never longer than it.
//!
//! All coordinates are `i64` in a unit the caller chooses. No result contains a floating-point
//! number. A result that does not fit its type is an error; nothing wraps or saturates.
//!
//! The strip has a fixed width on the x axis and starts at y = 0. Its length, along the y axis, is
//! what a packing tries to keep small.
//!
//! # Example
//!
//! ```
//! use stripnest::{Clearance, Item, PackOptions, pack_rectangles, shelf_rectangles};
//!
//! let clearance = Clearance { item: 5, edge: 5, end: 5 };
//! let items = [
//!     Item::new("wide", 250, 100),
//!     Item::new("square", 120, 120).with_may_turn(true),
//!     Item::new("wide", 250, 100),
//! ];
//! let packing = shelf_rectangles(560, &items, clearance)?;
//!
//! // The tallest item comes first, and one wide item fits beside it.
//! assert_eq!((packing.placements[1].x, packing.placements[1].y), (5, 5));
//! assert_eq!((packing.placements[0].x, packing.placements[0].y), (130, 5));
//! assert_eq!(packing.strip_length, 5 + 120 + 5 + 100 + 5);
//!
//! // The search never makes the strip longer.
//! let packed = pack_rectangles(560, &items, clearance, PackOptions::rounds(100))?;
//! assert!(packed.strip_length <= packing.strip_length);
//! # Ok::<(), stripnest::PackError>(())
//! ```
//!
//! # Same input, same result
//!
//! The same input, seed and round limit give the same result on every platform, for one version of
//! this crate. A time limit makes the number of rounds depend on the machine;
//! [`Packing::rounds_completed`] is the round limit that reproduces such a result. A new minor
//! version may use another search method and give other placements for the same input.
//!
//! # Platforms
//!
//! The crate needs `std`, for the clock behind the time limit. The clock is read only when a time
//! limit is set.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

mod error;
mod options;
mod packing;
mod polygon;
#[cfg(feature = "print")]
pub mod print;
mod search;
mod shelf;
mod skyline;

pub use error::{InvalidInput, PackError};
pub use options::PackOptions;
pub use packing::{Clearance, Item, Packing, Placement};
pub use polygon::{Point, PolygonItem, pack_polygons, rectangular_mask, validate_polygon_layout};
pub use search::pack_rectangles;
pub use shelf::shelf_rectangles;

/// Runs the example of the README as a test.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct Readme;
