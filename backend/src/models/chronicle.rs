use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

// ── CHRONICLE ENTRY ───────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChronicleEntry {
    pub id: Uuid,
    pub timestamp: DateTime<Utc>,
    pub event_type: EventType,
    pub system_id: Uuid,
    pub participants: Vec<ChronicleParticipant>,
    pub narrative: String,
    pub significance: f32,
    pub data: serde_json::Value,
    pub attributed_to: Vec<Uuid>,
}

// ── EVENT TYPE ────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum EventType {
    EngagementResolved,
    ShipDestroyed,
    CrewCasualty,
    FactionBorderChange,
    EconomicShift,
    SystemCivilizationChange,
    CorporationFounded,
    TerritoryEstablished,
    DiplomaticAgreement,
    MajorBattleResolved,
    ShipyardCompleted,
    FirstContact,
}

// ── PARTICIPANT ───────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChronicleParticipant {
    pub entity_type: ParticipantEntityType,
    pub entity_id: Uuid,
    pub name: String,
    pub role: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum ParticipantEntityType {
    Player,
    Ship,
    CrewMember,
    Faction,
    System,
    Station,
    Npc,
}
