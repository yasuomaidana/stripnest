//! Deterministic integer geometry for laying flat shapes out on a strip of fixed width.
//!
//! All coordinates are `i64` in a unit the caller chooses. No result contains a floating-point
//! number, and the same input gives the same output on every platform. A result that does not fit
//! its type is an error; nothing wraps or saturates.
//!
//! The strip has a fixed width on the x axis and starts at y = 0. Its length is what a packing
//! tries to keep small.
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
//! # Ok::<(), stripnest::PackError<&str>>(())
//! ```

#![forbid(unsafe_code)]
#![deny(missing_docs)]

mod error;
mod options;
mod packing;
mod search;
mod shelf;
mod skyline;

pub use error::{InvalidInput, PackError};
pub use options::PackOptions;
pub use packing::{Clearance, Item, Packing, Placement};
pub use search::pack_rectangles;
pub use shelf::shelf_rectangles;

/// Runs the example of the README as a test.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct Readme;
