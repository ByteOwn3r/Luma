//! Shared editing and search logic for desktop and mobile clients.

pub mod editing;
pub mod fuzzy;

mod ios_ffi;

#[cfg(feature = "mobile-git")]
pub mod mobile_git;

pub mod palettes;

#[cfg(feature = "mobile-reader")]
pub mod reader;
