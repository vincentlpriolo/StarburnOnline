use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

// ── SHIP ──────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ship {
    pub id: Uuid,
    pub name: String,
    pub class: ShipClass,
    pub manufacturer: Manufacturer,
    pub hull_current: f32,
    pub hull_max: f32,
    pub shields_current: f32,
    pub shields_max: f32,
    pub capacitor_current: f32,
    pub capacitor_max: f32,
    pub position: SystemPosition,
    pub status: ShipStatus,
    pub crew_ids: Vec<Uuid>,
    pub captain_id: Uuid,
    pub corporation_id: Option<Uuid>,
    pub history: Vec<Uuid>,
    pub dry_dock: Option<DryDockState>,
    pub modifications: Vec<Modification>,
    pub acquired_via: AcquisitionPath,
    pub created_at: DateTime<Utc>,
}

// ── SHIP CLASS ────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum ShipClass {
    // Combat classes
    Frigate,
    Destroyer,
    Cruiser,
    BattleCruiser,
    Battleship,
    Carrier,
    Dreadnought,
    Supercarrier,
    // Industrial classes
    Hauler,
    Freighter,
    MegaFreighter,
    Extractor,
    MobileRefinery,
    // Specialist classes
    Scout,
    Stealth,
    ElectronicWarfare,
    Logistics,
    // Frontier classes
    ColonyShip,
    ConstructionVessel,
    SurveyShip,
}

// ── MANUFACTURER ──────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum Manufacturer {
    CompactFabrication,
    HegemonryImperialYards,
    FrontierAssembly,
    AncientRecovered,
    PlayerBuilt(Uuid),
    Unknown,
}

// ── ACQUISITION PATH ──────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum AcquisitionPath {
    FactionPurchase(Uuid),
    OpenMarket,
    Salvage { origin: Option<Uuid> },
    Capture { from: Uuid },
    PlayerBuilt { shipyard: Uuid },
    MissionReward(Uuid),
}

// ── POSITION ──────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemPosition {
    pub system_id: Uuid,
    pub x: f64,
    pub y: f64,
    pub heading: f64,
    pub speed: f64,
}

// ── SHIP STATUS ───────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum ShipStatus {
    Active,
    Docked,
    InDryDock,
    Disabled,
    Destroyed,
    InTransit,
    Captured,
}

// ── DRY DOCK ──────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DryDockState {
    pub since: DateTime<Utc>,
    pub location: Uuid,
    pub skeleton_crew: Vec<Uuid>,
    pub readiness: f32,
    pub maintenance_current: bool,
}

// ── MODIFICATIONS ─────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Modification {
    pub id: Uuid,
    pub name: String,
    pub slot: ModificationSlot,
    pub tier: ModificationTier,
    pub effects: Vec<StatModifier>,
    pub source: String,
    pub installed_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum ModificationSlot {
    Weapon,
    Shield,
    Armor,
    Engine,
    Sensor,
    Cargo,
    Special,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum ModificationTier {
    Standard,
    Improved,
    Superior,
    Experimental,
    Legendary,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StatModifier {
    pub stat: String,
    pub additive: f32,
    pub multiplier: f32,
}
