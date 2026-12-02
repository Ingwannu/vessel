//! Desktop client for the Vessel 1 daemon's Paseo protocol.
//!
//! Transport handles authenticated connection generations and message routing.
//! Each domain owns its decoding and exposes typed results to the app.

pub mod agents;
pub mod changes;
pub mod composer;
pub mod files;
pub mod host_setup;
pub mod notices;
pub mod plugins;
pub mod projects;
pub mod schedules;
pub mod settings;
pub mod terminals;
pub mod transport;
