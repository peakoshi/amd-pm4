//! Safe gfx7 PM4 decoding, building, indirect-buffer walking, and shadow state.
//!
//! Offsets and register addresses use dwords; GPU memory addresses use bytes.
//! Parsing does not execute waits, memory writes, draws, or fences. Consumers
//! must implement those effects and preserve ordering.
#![cfg_attr(not(test), no_std)]
#![forbid(unsafe_code)]

extern crate alloc;

pub mod builder;
pub mod packet;
pub mod registers;
pub mod state;
pub mod walk;

pub use registers::regs;

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
#[allow(dead_code)]
struct ReadmeDoctests;
