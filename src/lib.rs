//! Hydrant — synthetic data generator for testing data systems.
//!
//! Hydrant produces realistic but deliberately messy event streams — skewed, late,
//! and out of order — so a data system can be exercised against the kind of input it
//! finds hardest.
//!
//! Today it generates synthetic HTTP request analytics; see [`http_request`]. As more
//! kinds of synthetic data are added, each will live in its own sibling module.

pub mod http_request;
