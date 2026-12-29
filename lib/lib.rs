//! Project logic library, written in idiomatic Rust. This doesn't handle
//! anything other than serialization and certainly no I/O shennanigans.
//! It will also re-exports everything required by the binary to function.

mod abilities;
mod campaign;
mod chapters;
mod characters;
mod error;
mod items;
mod locations;
pub(crate) mod stores;

// re-exports
pub use abilities::*;
pub use campaign::*;
pub use chapters::*;
pub use characters::*;
pub use error::*;
pub use items::*;
pub use locations::*;
