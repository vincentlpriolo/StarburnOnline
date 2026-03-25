//! Core data model for Starburn Online.
//!
//! Every struct here is a domain concept. All structs derive
//! Serialize, Deserialize, Debug, and Clone. These are pure data —
//! no methods, no logic, no database coupling.

pub mod chronicle;
pub mod crew;
pub mod economy;
pub mod engagement;
pub mod faction;
pub mod ship;
pub mod system;
