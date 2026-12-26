//! # cocapn-glue-core
//!
//! Cross-tier wire protocol unifying all FLUX ISA packages (mini/std/edge/thor).
//! `#![no_std]` by default. Needs an allocator. The `std` feature adds the tile cache and
//! `Config::from_env`, `async` adds an async transport trait.

#![no_std]

extern crate alloc;
#[cfg(feature = "std")]
extern crate std;

#[cfg(all(doctest, feature = "std"))]
#[doc = include_str!("../README.md")]
struct ReadmeExamples;

pub mod config;
pub mod discovery;
pub mod plato;
pub mod provenance;
pub mod wire;

pub use wire::TierId;
