//! Templates: how a whole window or panel is laid out, its parts left for the app to fill.
//!
//! # Owns
//!
//! - [`list_detail`], a list beside the detail of its selected row.
//!
//! # Not here
//!
//! - The page, the containers and the full-screen backdrop: [`crate::layout`]. What fills a
//!   template: [`crate::component`].

pub mod list_detail;
