//! L'interface du portfolio.
//!
//! Les pages sont rendues au moment de la génération. Seuls [`catalog`], [`islands`]
//! et le client sont aussi compilés en WebAssembly pour le navigateur.

pub mod catalog;
pub mod islands;

#[cfg(target_arch = "wasm32")]
mod client;

#[cfg(not(target_arch = "wasm32"))]
pub mod cards;
#[cfg(not(target_arch = "wasm32"))]
pub mod components;
#[cfg(not(target_arch = "wasm32"))]
pub mod footer;
#[cfg(not(target_arch = "wasm32"))]
pub mod github;
#[cfg(not(target_arch = "wasm32"))]
pub mod header;
#[cfg(not(target_arch = "wasm32"))]
pub mod layout;
#[cfg(not(target_arch = "wasm32"))]
pub mod navigation;
#[cfg(not(target_arch = "wasm32"))]
pub mod sections;

#[cfg(not(target_arch = "wasm32"))]
pub use layout::{Ctx, page};
