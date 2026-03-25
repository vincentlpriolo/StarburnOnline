use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

// ── ENGAGEMENT ────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Engagement {
    pub id: Uuid,
    pub system_id: Uuid,
    pub engagement_type: EngagementType,
    pub participants: Vec<EngagementParticipant>,
    pub phase: EngagementPhase,
    pub started_at: DateTime<Utc>,
    pub resolved_at: Option<DateTime<Utc>>,
    pub decisions: Vec<Decision>,
    pub outcomes: Vec<Outcome>,
    pub status: EngagementStatus,
    pub fleet_context: Option<FleetContext>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum EngagementType {
    Naval,
    Boarding,
    Chase,
    Ambush,
    Siege,
    FleetAction,
    Standoff,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum EngagementStatus {
    Pending,
    Active,
    Paused,
    Resolved,
    Abandoned,
}

// ── PARTICIPANTS ──────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EngagementParticipant {
    pub ship_id: Uuid,
    pub faction_id: Option<Uuid>,
    pub side: EngagementSide,
    pub role: FleetRole,
    pub joined_at: DateTime<Utc>,
    pub left_at: Option<DateTime<Utc>>,
    pub exit_reason: Option<ParticipantExitReason>,
    pub damage_dealt: f32,
    pub damage_received: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum EngagementSide {
    Attacker,
    Defender,
    ThirdParty,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum ParticipantExitReason {
    Destroyed,
    Surrendered,
    Fled,
    Boarded,
    DisabledAndCaptured,
    AlliedVictory,
}

// ── PHASES ────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum EngagementPhase {
    Approach,
    Opening,
    Melee,
    Rout,
    Disengagement,
    Aftermath,
}

// ── DECISIONS ─────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Decision {
    pub timestamp: DateTime<Utc>,
    pub decided_by: Uuid,
    pub decision_type: DecisionType,
    pub context: serde_json::Value,
    pub outcome: Option<Uuid>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum DecisionType {
    Engage,
    Flee,
    Surrender,
    NegotiateCeasefire,
    BoardEnemy,
    RepelBoarders,
    FocusFire,
    Reposition,
    LaunchFighters,
    RecoverFighters,
    EmergencyRepairs,
}

// ── OUTCOMES ──────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Outcome {
    pub outcome_type: OutcomeType,
    pub description: String,
    pub consequences: Vec<Consequence>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum OutcomeType {
    Victory,
    Defeat,
    Draw,
    Retreat,
    MutualDestruction,
    Ceasefire,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Consequence {
    pub target_id: Uuid,
    pub consequence_type: String,
    pub value: f32,
    pub description: String,
}

// ── FLEET CONTEXT ─────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FleetContext {
    pub battle_id: Uuid,
    pub friendly_fleet: Uuid,
    pub enemy_fleet: Uuid,
    pub player_role: FleetRole,
    pub npc_fleet_commander: Option<Uuid>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum FleetRole {
    CombatScreening,
    LogisticsSupport,
    IntelligenceEwar,
    StrikeElement,
    CapitalSupport,
}
