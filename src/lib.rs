// Copyright 2026 The Libernet Team
// SPDX-License-Identifier: Apache-2.0

#![doc = include_str!("../README.md")]

#[cfg(feature = "cipher")]
mod cipher;

mod params;
mod poseidon;

#[cfg(feature = "bls12_381")]
pub mod bls12_381;

#[cfg(feature = "bluesky")]
pub mod bluesky;

#[cfg(feature = "bn254")]
pub mod bn254;

#[cfg(feature = "cipher")]
pub use cipher::*;

#[cfg(feature = "goldilocks")]
pub mod goldilocks;

#[cfg(feature = "koalabear")]
pub mod koalabear;

#[cfg(feature = "schraderbrau")]
pub mod schraderbrau;

pub use poseidon::*;

#[cfg(feature = "bls12_381")]
pub use bls12_381::*;

#[cfg(feature = "bluesky")]
pub use bluesky::*;

#[cfg(feature = "bn254")]
pub use bn254::*;

#[cfg(feature = "goldilocks")]
pub use goldilocks::*;

#[cfg(feature = "koalabear")]
pub use koalabear::*;

#[cfg(feature = "schraderbrau")]
pub use schraderbrau::*;
