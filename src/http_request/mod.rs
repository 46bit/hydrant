//! Synthetic HTTP request analytics.
//!
//! A [`Shapefile`] fixes the (heavily skewed) per-domain traffic shape up front;
//! [`HttpRequestEventGenerator`] then samples individual [`HttpRequestEvent`]s
//! against it, and [`EventAger`] scatters their timestamps so events arrive late
//! and out of order.

mod event;
mod generator;
mod shapefile;

pub use event::HttpRequestEvent;
pub use generator::{EventAger, HttpRequestEventGenerator};
pub use shapefile::{Domain, DomainSelector, HostnamePool, Shapefile};
