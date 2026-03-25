use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::economy::EconomicStatus;
use super::ship::Manufacturer;

// ── FACTION ───────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Faction {
    pub id: Uuid,
    pub name: String,
    pub faction_type: FactionType,
    pub population: u64,
    pub territory: Vec<Uuid>,
    pub economic_status: EconomicStatus,
    pub military_strength: f32,
    pub expansion_vector: Option<ExpansionVector>,
    pub internal_factions: Vec<InternalFaction>,
    pub relationships: Vec<FactionRelationship>,
    pub manufacturer: Option<Manufacturer>,
    pub history: Vec<Uuid>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum FactionType {
    MajorCivilization,
    MinorState,
    PlayerCorporation,
    PlayerAlliance,
    Pirate,
    Merchant,
    AlienCivilization,
    AncientRemnant,
}

// ── INTERNAL FACTIONS ─────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InternalFaction {
    pub id: Uuid,
    pub name: String,
    pub ideology: String,
    pub influence: f32,
    pub player_relationships: Vec<PlayerFactionRelationship>,
}

// ── FACTION RELATIONSHIPS ─────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FactionRelationship {
    pub faction_a: Uuid,
    pub faction_b: Uuid,
    pub standing: f32,
    pub status: DiplomaticStatus,
    pub last_changed: DateTime<Utc>,
    pub treaty: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum DiplomaticStatus {
    War,
    Hostile,
    Cold,
    Neutral,
    Cordial,
    Friendly,
    Allied,
}

// ── PLAYER REPUTATION ─────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FactionReputation {
    pub player_id: Uuid,
    pub faction_id: Uuid,
    pub standing: f32,
    pub history: Vec<ReputationEvent>,
    pub access_level: AccessLevel,
    pub active_contracts: Vec<Uuid>,
    pub known_infractions: Vec<Uuid>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum AccessLevel {
    Hostile,
    Unfriendly,
    Neutral,
    Trusted,
    Allied,
    Commissioned,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlayerFactionRelationship {
    pub player_id: Uuid,
    pub faction_id: Uuid,
    pub reputation: f32,
    pub access_level: AccessLevel,
    pub rank_within_faction: Option<String>,
    pub missions_completed: u32,
    pub last_interaction: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReputationEvent {
    pub timestamp: DateTime<Utc>,
    pub event_type: ReputationEventType,
    pub delta: f32,
    pub description: String,
    pub related_entity: Option<Uuid>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum ReputationEventType {
    MissionCompleted,
    MissionFailed,
    TradeCompleted,
    CombatAgainstEnemy,
    CombatAgainstAlly,
    Smuggling,
    Donation,
    Betrayal,
    Discovery,
    Diplomacy,
}

// ── EXPANSION ─────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExpansionVector {
    pub target_system_id: Uuid,
    pub priority: ExpansionPriority,
    pub method: ExpansionMethod,
    pub progress: f32,
    pub blocked_by: Vec<Uuid>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum ExpansionPriority {
    Critical,
    High,
    Medium,
    Low,
    Opportunistic,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum ExpansionMethod {
    Military,
    Economic,
    Cultural,
    Espionage,
    Colonization,
}
