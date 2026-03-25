use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

// ── MARKET STATE ──────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarketState {
    pub system_id: Uuid,
    pub orders: Vec<MarketOrder>,
    pub price_history: Vec<PricePoint>,
    pub npc_demand: Vec<DemandSignal>,
    pub supply_chain_status: Vec<SupplyChainLink>,
    pub last_updated: DateTime<Utc>,
}

// ── COMMODITY ─────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum Commodity {
    // Raw materials
    IronOre,
    TitaniumOre,
    RareEarths,
    CrystallineCompounds,
    Helium3,
    Deuterium,
    Ice,
    OrganicCompounds,
    // Refined goods
    SteelPlating,
    TitaniumAlloy,
    FusionCells,
    Electronics,
    AdvancedComposites,
    // Consumer goods
    Food,
    Medicine,
    LuxuryGoods,
    Colonists,
    // Military
    Ammunition,
    WeaponComponents,
    ShieldGenerators,
    // Contraband
    Narcotics,
    StolenGoods,
    WeaponsGrade,
    ClassifiedData,
}

// ── MARKET ORDERS ─────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarketOrder {
    pub id: Uuid,
    pub system_id: Uuid,
    pub commodity: Commodity,
    pub order_type: OrderType,
    pub price_per_unit: f32,
    pub quantity: u64,
    pub placed_by: Uuid,
    pub placed_at: DateTime<Utc>,
    pub expires_at: Option<DateTime<Utc>>,
    pub filled_quantity: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum OrderType {
    Buy,
    Sell,
}

// ── PRICE HISTORY ─────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PricePoint {
    pub commodity: Commodity,
    pub system_id: Uuid,
    pub price: f32,
    pub volume_traded: u64,
    pub timestamp: DateTime<Utc>,
}

// ── DEMAND ────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DemandSignal {
    pub commodity: Commodity,
    pub quantity: u64,
    pub price_ceiling: f32,
    pub source: DemandSource,
    pub urgency: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum DemandSource {
    Population,
    Military,
    Industrial,
    TradeRoute,
    Event,
    Faction,
    Player,
}

// ── SUPPLY CHAINS ─────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SupplyChainLink {
    pub source_system: Uuid,
    pub destination_system: Uuid,
    pub commodity: Commodity,
    pub volume_per_tick: f32,
    pub controlling_faction: Option<Uuid>,
    pub disruption_risk: f32,
    pub active: bool,
}

// ── ECONOMIC STATUS ───────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum EconomicStatus {
    Booming,
    Stable,
    Recession,
    Depression,
    Famine,
    Blockaded,
    Rebuilding,
}
