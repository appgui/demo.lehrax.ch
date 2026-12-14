//! `IDENTITY`, `ICONS` and `LOG_TARGETS`, as the root `Cargo.toml` states them: a crate of its
//! own, so that the crates below the application can have them too.

include!(concat!(env!("OUT_DIR"), "/branding.rs"));
