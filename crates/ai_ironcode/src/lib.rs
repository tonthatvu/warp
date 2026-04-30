// Minimal bridge crate to host IronCode components (MIT) for use inside Warp.
// We'll import selected pieces from ../IronCode and expose a small Rust API.

pub mod bm25;
pub mod wildcard;
pub mod shell;
pub mod ffi;

// Public re-exports for Warp integration
pub use bm25::CodeSearch;
pub use wildcard::WildcardMatcher;
