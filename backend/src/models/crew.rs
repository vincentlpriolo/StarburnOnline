use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

// ── CREW MEMBER ───────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CrewMember {
    pub id: Uuid,
    pub name: String,
    pub station: Station,
    pub rank: Rank,
    // Core performance stats — develop through experience
    pub competence: f32,
    pub morale: f32,
    pub fatigue: f32,
    pub loyalty: f32,
    pub readiness: f32,
    // Personality — weights that shape behavior and dialogue selection
    pub personality: PersonalityProfile,
    // History
    pub history: Vec<EngagementRecord>,
    pub ships_served: Vec<Uuid>,
    pub captains_served: Vec<Uuid>,
    pub decorations: Vec<Decoration>,
    pub disciplinary: Vec<DisciplinaryRecord>,
    // Relationships — affect combined performance
    pub relationships: Vec<CrewRelationship>,
    // Standing orders from captain
    pub standing_orders: StationOrders,
    // Specializations developed through experience
    pub specializations: Vec<Specialization>,
    pub status: CrewStatus,
    pub current_ship: Option<Uuid>,
    pub joined_at: DateTime<Utc>,
}

// ── PERSONALITY ───────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PersonalityProfile {
    pub caution: f32,
    pub aggression: f32,
    pub composure: f32,
    pub ambition: f32,
    pub integrity: f32,
    pub adaptability: f32,
}

// ── STATION ───────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum Station {
    Command,
    Helm,
    Tactical,
    Sensors,
    Engineering,
    Comms,
    Medical,
    Intelligence,
    FlightOps,
    Science,
}

// ── RANK ──────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
pub enum Rank {
    Recruit,
    Crewman,
    AbleCrewman,
    PettyOfficer,
    ChiefPettyOfficer,
    Ensign,
    Lieutenant,
    Commander,
    Captain,
    Commodore,
}

// ── STANDING ORDERS ───────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StationOrders {
    pub reporting_threshold: ReportingThreshold,
    pub engagement_doctrine: Option<EngagementDoctrine>,
    pub escalation_authority: EscalationAuthority,
    pub priority_targets: Vec<TargetPriority>,
    pub retreat_threshold: Option<f32>,
    pub custom_notes: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum ReportingThreshold {
    ReportAll,
    SignificantOnly,
    CriticalOnly,
    FullAutonomy,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum EngagementDoctrine {
    Defensive,
    Cautious,
    Standard,
    Aggressive,
    WeaponsFree,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum EscalationAuthority {
    CaptainOnly,
    StationChief,
    SeniorOfficer,
    Automatic,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum TargetPriority {
    Nearest,
    Weakest,
    StrongestThreat,
    CapitalShips,
    SmallCraft,
    Custom(String),
}

// ── CREW STATUS ───────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum CrewStatus {
    Active,
    Injured,
    Incapacitated,
    OnLeave,
    Detained,
    MissingInAction,
    KilledInAction,
    Deserted,
    Transferred,
}

// ── RELATIONSHIPS ─────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CrewRelationship {
    pub with_crew_id: Uuid,
    pub quality: f32,
    pub history: Vec<RelationshipEvent>,
    pub professional_synergy: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RelationshipEvent {
    pub timestamp: DateTime<Utc>,
    pub event_type: RelationshipEventType,
    pub description: String,
    pub impact: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum RelationshipEventType {
    ServedTogether,
    SavedLife,
    Conflict,
    SharedVictory,
    SharedDefeat,
    Mentored,
    Betrayed,
    Reconciled,
}

// ── SPECIALIZATION ────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum Specialization {
    // Combat
    Gunnery,
    Boarding,
    PointDefense,
    ElectronicWarfare,
    // Engineering
    HullRepair,
    ShieldTuning,
    FieldModification,
    DamageControl,
    // Navigation
    Astrometry,
    FtlCalibration,
    Evasion,
    // Science/Medical
    Xenobiology,
    FieldMedicine,
    SensorAnalysis,
    // Social
    Negotiation,
    Intimidation,
    Intelligence,
    Smuggling,
}

// ── ENGAGEMENT RECORD ─────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EngagementRecord {
    pub engagement_id: Uuid,
    pub timestamp: DateTime<Utc>,
    pub station_during: Station,
    pub performance_rating: f32,
    pub notable_actions: Vec<String>,
    pub injuries_sustained: bool,
}

// ── DECORATIONS & DISCIPLINE ──────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Decoration {
    pub id: Uuid,
    pub name: String,
    pub description: String,
    pub awarded_at: DateTime<Utc>,
    pub awarded_by: Uuid,
    pub engagement_id: Option<Uuid>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DisciplinaryRecord {
    pub id: Uuid,
    pub offense: String,
    pub severity: DisciplinarySeverity,
    pub timestamp: DateTime<Utc>,
    pub resolution: String,
    pub pardoned: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum DisciplinarySeverity {
    Minor,
    Moderate,
    Serious,
    CourtMartial,
}
