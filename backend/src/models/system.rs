use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

// ── SYSTEM ────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct System {
    pub id: Uuid,
    pub name: String,
    pub zone: UniverseZone,
    pub security: f32,
    pub civilization_index: f32,
    pub controlling_faction: Option<Uuid>,
    pub contested: bool,
    pub connections: Vec<Uuid>,
    pub npc_presence: Vec<NpcPresence>,
    pub infrastructure: Vec<Infrastructure>,
    pub resources: Vec<ResourceDeposit>,
    pub history: Vec<Uuid>,
    pub market: Option<Uuid>,
    pub patrol_density: f32,
    pub response_time_seconds: u32,
}

// ── UNIVERSE ZONE ─────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum UniverseZone {
    Core,
    Transition,
    Frontier,
    DeepFrontier,
    Unknown,
}

// ── NPC PRESENCE ──────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NpcPresence {
    pub faction_id: Uuid,
    pub presence_type: NpcPresenceType,
    pub strength: f32,
    pub established_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum NpcPresenceType {
    Patrol,
    TradeConvoy,
    PirateRaiders,
    MiningOperation,
    ResearchExpedition,
    MilitaryFleet,
    Smugglers,
    Refugees,
    Salvagers,
}

// ── INFRASTRUCTURE ────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Infrastructure {
    pub id: Uuid,
    pub name: String,
    pub infrastructure_type: InfrastructureType,
    pub controlling_faction: Option<Uuid>,
    pub condition: f32,
    pub operational: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum InfrastructureType {
    SpaceStation,
    OrbitalDock,
    MiningPlatform,
    DefensePlatform,
    TradeHub,
    ResearchOutpost,
    FuelDepot,
    CommRelay,
    Shipyard,
}

// ── RESOURCE DEPOSITS ─────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourceDeposit {
    pub id: Uuid,
    pub resource_type: String,
    pub quantity_remaining: f32,
    pub extraction_difficulty: f32,
    pub x: f64,
    pub y: f64,
    pub discovered_by: Option<Uuid>,
    pub currently_mined_by: Option<Uuid>,
}
