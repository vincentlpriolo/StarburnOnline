# Starburn Online — Data Model Reference

This document describes every struct and enum in `backend/src/models/`. It is the canonical reference for the shape of the game's data. Reading this document should give a developer a complete understanding of what Starburn Online models without requiring any other documentation.

All types live in `backend/src/models/`. All structs derive `Serialize`, `Deserialize`, `Debug`, `Clone`. All float stats are `f32` in range 0.0–1.0 unless noted. All entity identifiers are `Uuid`. All timestamps are `DateTime<Utc>`.

---

## ship.rs — Ships

### Ship

The central player-controlled entity. A ship has a hull class, manufacturer, physical stats, a crew roster, modification slots, and a persistent history recorded in the chronicle.

| Field | Type | Notes |
|-------|------|-------|
| id | Uuid | Primary identifier |
| name | String | Player-assigned |
| class | ShipClass | Permanent — hull class is a role, not a tier |
| manufacturer | Manufacturer | Determines UI theme |
| hull_current / hull_max | f32 | Absolute HP, not 0–1 |
| shields_current / shields_max | f32 | Absolute, not 0–1 |
| capacitor_current / capacitor_max | f32 | Energy pool for active systems |
| position | SystemPosition | Current location in space |
| status | ShipStatus | Operational state |
| crew_ids | Vec\<Uuid\> | Ordered by command hierarchy |
| captain_id | Uuid | Player account |
| corporation_id | Option\<Uuid\> | If part of a player corporation |
| history | Vec\<Uuid\> | Chronicle entry IDs |
| dry_dock | Option\<DryDockState\> | Present when ship is in dry dock |
| modifications | Vec\<Modification\> | Installed mods |
| acquired_via | AcquisitionPath | How the ship was obtained |
| created_at | DateTime\<Utc\> | Ship creation timestamp |

### ShipClass

22 variants across four categories. Hull class is permanent — a Frigate is not a beginner ship. Every class has deep specialized relevance.

**Combat**: Frigate, Destroyer, Cruiser, BattleCruiser, Battleship, Carrier, Dreadnought, Supercarrier
**Industrial**: Hauler, Freighter, MegaFreighter, Extractor, MobileRefinery
**Specialist**: Scout, Stealth, ElectronicWarfare, Logistics
**Frontier**: ColonyShip, ConstructionVessel, SurveyShip

### Manufacturer

Determines the ship's UI theme. Data-carrying variants for player-built ships.

- **CompactFabrication** — amber on dark, industrial
- **HegemonryImperialYards** — navy and gold, authoritarian
- **FrontierAssembly** — phosphor green, rough
- **AncientRecovered** — non-human palette
- **PlayerBuilt(Uuid)** — corporation ID, custom theme
- **Unknown** — salvage, stolen

### AcquisitionPath

How the ship was obtained. Each path has narrative texture and political implications.

- FactionPurchase(Uuid) — bought from a faction
- OpenMarket — purchased on the open market
- Salvage { origin: Option\<Uuid\> } — recovered wreck
- Capture { from: Uuid } — taken in combat
- PlayerBuilt { shipyard: Uuid } — constructed at a player shipyard
- MissionReward(Uuid) — earned through a mission

### SystemPosition

2D plane coordinates in AU (astronomical units). f64 for coordinates because they are spatial, not 0–1 stats.

| Field | Type | Notes |
|-------|------|-------|
| system_id | Uuid | Which system |
| x, y | f64 | AU-scale position |
| heading | f64 | Radians, 0 = galactic north |
| speed | f64 | AU per tick |

Design decision: 2D is sufficient for a browser MMO. 3D adds UI complexity without gameplay benefit.

### ShipStatus

Operational state machine: Active, Docked, InDryDock, Disabled, Destroyed, InTransit, Captured.

InTransit is distinct from Active because FTL transit has different rules (no combat, no interaction). Captured is a holding state between engagement resolution and ownership transfer.

### DryDockState

Present when a ship is in dry dock. Readiness degrades over time without maintenance.

### Modification, ModificationSlot, ModificationTier, StatModifier

Slot-based modification system. Each mod occupies one slot (Weapon, Shield, Armor, Engine, Sensor, Cargo, Special) at a tier (Standard through Legendary). Effects are expressed as StatModifier pairs (stat name + additive/multiplier). String-keyed stats allow new stats without schema changes.

---

## crew.rs — Crew Members

### CrewMember

The human layer of the game. Crew are persistent entities with UUIDs, histories, and relationships that survive session boundaries. They are never instantiated fresh.

| Field | Type | Notes |
|-------|------|-------|
| id | Uuid | Primary identifier |
| name | String | Generated or player-renamed |
| station | Station | Current assignment |
| rank | Rank | Authority level |
| competence | f32 | 0–1, develops through experience |
| morale | f32 | 0–1, affected by events |
| fatigue | f32 | 0–1, accumulates over time |
| loyalty | f32 | 0–1, to current captain |
| readiness | f32 | 0–1, degrades in dry dock |
| personality | PersonalityProfile | Shapes behavior and dialogue |
| history | Vec\<EngagementRecord\> | Combat history |
| ships_served | Vec\<Uuid\> | Previous assignments |
| captains_served | Vec\<Uuid\> | Previous captains |
| decorations | Vec\<Decoration\> | Awards and medals |
| disciplinary | Vec\<DisciplinaryRecord\> | Infractions |
| relationships | Vec\<CrewRelationship\> | With other crew |
| standing_orders | StationOrders | Captain's directives |
| specializations | Vec\<Specialization\> | Expertise areas |
| status | CrewStatus | Active, Injured, KIA, etc. |
| current_ship | Option\<Uuid\> | May be unassigned |
| joined_at | DateTime\<Utc\> | When they joined the crew |

### PersonalityProfile

Six f32 weights (0–1) set at creation, drifting slowly through experience: caution, aggression, composure (performance under pressure), ambition (career motivation), integrity (affects loyalty drift), adaptability (cross-hull adjustment speed).

### Station

10 variants: Command, Helm, Tactical, Sensors, Engineering, Comms, Medical, Intelligence, FlightOps, Science. Each maps to a bridge panel in the UI.

### Rank

10 levels from Recruit to Commodore. Derives PartialOrd/Ord so ranks can be compared directly for authority checks. Variant order matters — Recruit < Crewman < ... < Commodore.

### StationOrders

The captain's standing directives to each station. Controls what crew surface and how they act autonomously.

- **ReportingThreshold**: ReportAll, SignificantOnly, CriticalOnly, FullAutonomy
- **EngagementDoctrine**: Defensive, Cautious, Standard, Aggressive, WeaponsFree
- **EscalationAuthority**: CaptainOnly, StationChief, SeniorOfficer, Automatic
- **TargetPriority**: Nearest, Weakest, StrongestThreat, CapitalShips, SmallCraft, Custom(String)

### CrewRelationship

Relationship between two crew members. Quality ranges -1.0 to 1.0. professional_synergy is a combat performance modifier. History tracks relationship events (ServedTogether, SavedLife, Conflict, SharedVictory, SharedDefeat, Mentored, Betrayed, Reconciled).

### Specialization

18 variants across five domains: Combat (Gunnery, Boarding, PointDefense, ElectronicWarfare), Engineering (HullRepair, ShieldTuning, FieldModification, DamageControl), Navigation (Astrometry, FtlCalibration, Evasion), Science (Xenobiology, FieldMedicine, SensorAnalysis), Social (Negotiation, Intimidation, Intelligence, Smuggling).

### CrewStatus

9 states: Active, Injured, Incapacitated, OnLeave, Detained, MissingInAction, KilledInAction, Deserted, Transferred. KilledInAction is permanent — crew who die are gone.

---

## system.rs — Star Systems

### System

A star system in the universe. Has a zone, security level, civilization index, and various contents.

| Field | Type | Notes |
|-------|------|-------|
| id | Uuid | Primary identifier |
| name | String | System name |
| zone | UniverseZone | Core through Unknown |
| security | f32 | 0–1, drives NPC response |
| civilization_index | f32 | 0–1, drives NPC investment |
| controlling_faction | Option\<Uuid\> | May be unclaimed |
| contested | bool | Active dispute |
| connections | Vec\<Uuid\> | Jump connections to other systems |
| npc_presence | Vec\<NpcPresence\> | Who's here |
| infrastructure | Vec\<Infrastructure\> | Built structures |
| resources | Vec\<ResourceDeposit\> | Minable deposits |
| history | Vec\<Uuid\> | Chronicle entry IDs |
| market | Option\<Uuid\> | Market state reference |
| patrol_density | f32 | Security response speed |
| response_time_seconds | u32 | Time for security to arrive |

### UniverseZone

5 zones with distinct characters: Core (trillion-population civilizations), Transition (contested, player-NPC interweave), Frontier (minimal NPC, maximum opportunity), DeepFrontier (genuine wilderness), Unknown (unmapped).

### NpcPresence / NpcPresenceType

NPC actors in a system. Types: Patrol, TradeConvoy, PirateRaiders, MiningOperation, ResearchExpedition, MilitaryFleet, Smugglers, Refugees, Salvagers.

### Infrastructure / InfrastructureType

Persistent structures: SpaceStation, OrbitalDock, MiningPlatform, DefensePlatform, TradeHub, ResearchOutpost, FuelDepot, CommRelay, Shipyard. Each has condition (f32) and operational status.

### ResourceDeposit

Minable resources with quantity, difficulty, and ownership tracking.

---

## engagement.rs — Engagements

### Engagement

Real-time engagement resolution. Phase-based but continuous — time passes during phases.

| Field | Type | Notes |
|-------|------|-------|
| id | Uuid | Primary identifier |
| system_id | Uuid | Where it's happening |
| engagement_type | EngagementType | Naval, Boarding, Chase, etc. |
| participants | Vec\<EngagementParticipant\> | All involved ships |
| phase | EngagementPhase | Current phase |
| started_at | DateTime\<Utc\> | When it began |
| resolved_at | Option\<DateTime\<Utc\>\> | When it ended |
| decisions | Vec\<Decision\> | Captain/crew decisions |
| outcomes | Vec\<Outcome\> | Results |
| status | EngagementStatus | Pending through Abandoned |
| fleet_context | Option\<FleetContext\> | If part of a larger battle |

### EngagementType

7 types: Naval, Boarding, Chase, Ambush, Siege, FleetAction, Standoff.

### EngagementPhase

6 phases: Approach, Opening, Melee, Rout, Disengagement, Aftermath.

### EngagementParticipant

Tracks each ship's involvement including side (Attacker/Defender/ThirdParty), fleet role, damage dealt/received, and exit reason if they left early (Destroyed, Surrendered, Fled, Boarded, DisabledAndCaptured, AlliedVictory).

### Decision / DecisionType

Decisions made during combat by captain or crew. 11 types: Engage, Flee, Surrender, NegotiateCeasefire, BoardEnemy, RepelBoarders, FocusFire, Reposition, LaunchFighters, RecoverFighters, EmergencyRepairs. Context is stored as serde_json::Value for flexibility.

### Outcome / OutcomeType / Consequence

Results of an engagement. 6 outcome types (Victory, Defeat, Draw, Retreat, MutualDestruction, Ceasefire) with associated consequences targeting specific entities.

### FleetContext / FleetRole

When an engagement is part of a larger battle. 5 roles: CombatScreening, LogisticsSupport, IntelligenceEwar, StrikeElement, CapitalSupport. Players participate as individual captains, not fleet commanders.

---

## chronicle.rs — Chronicle

### ChronicleEntry

The permanent record. Append-only. Never deleted. Every significant event attributed and publicly readable.

| Field | Type | Notes |
|-------|------|-------|
| id | Uuid | Primary identifier |
| timestamp | DateTime\<Utc\> | When it happened |
| event_type | EventType | Category |
| system_id | Uuid | Where |
| participants | Vec\<ChronicleParticipant\> | Who was involved |
| narrative | String | Generated from template |
| significance | f32 | Drives news feed prominence |
| data | serde_json::Value | Raw event data for queries |
| attributed_to | Vec\<Uuid\> | Who gets reputation credit |

### EventType

12 initial types: EngagementResolved, ShipDestroyed, CrewCasualty, FactionBorderChange, EconomicShift, SystemCivilizationChange, CorporationFounded, TerritoryEstablished, DiplomaticAgreement, MajorBattleResolved, ShipyardCompleted, FirstContact. Extensible — new types added as systems grow.

### ChronicleParticipant / ParticipantEntityType

Identifies who was involved. Entity types: Player, Ship, CrewMember, Faction, System, Station, Npc. Each participant has a name and role string for narrative generation.

---

## faction.rs — Factions

### Faction

NPC civilizations and player organizations. Major factions have populations in the trillions.

| Field | Type | Notes |
|-------|------|-------|
| id | Uuid | Primary identifier |
| name | String | Faction name |
| faction_type | FactionType | Scale and nature |
| population | u64 | In trillions for major civs |
| territory | Vec\<Uuid\> | Controlled system IDs |
| economic_status | EconomicStatus | Current economic state |
| military_strength | f32 | 0–1 relative power |
| expansion_vector | Option\<ExpansionVector\> | Current expansion target |
| internal_factions | Vec\<InternalFaction\> | Political subgroups |
| relationships | Vec\<FactionRelationship\> | With other factions |
| manufacturer | Option\<Manufacturer\> | If they build ships |
| history | Vec\<Uuid\> | Chronicle entry IDs |

### FactionType

8 types: MajorCivilization, MinorState, PlayerCorporation, PlayerAlliance, Pirate, Merchant, AlienCivilization, AncientRemnant.

### InternalFaction

Political subgroups within a faction. Players can influence internal faction balance through relationship building.

### FactionRelationship / DiplomaticStatus

How factions relate to each other. 7 statuses from War to Allied.

### FactionReputation / AccessLevel

Player standing with factions. Not a number — a relationship history. 6 access levels: Hostile, Unfriendly, Neutral, Trusted, Allied, Commissioned. Commissioned is a formal faction role — expansion content earned through relationship history.

### PlayerFactionRelationship

A player's detailed standing including reputation score, access level, rank within faction, and interaction history.

### ReputationEvent / ReputationEventType

10 event types that shift reputation: MissionCompleted, MissionFailed, TradeCompleted, CombatAgainstEnemy, CombatAgainstAlly, Smuggling, Donation, Betrayal, Discovery, Diplomacy.

### ExpansionVector

Describes a faction's territorial ambitions. Priority (Critical through Opportunistic), method (Military, Economic, Cultural, Espionage, Colonization), and what blocks them.

---

## economy.rs — Economy

### MarketState

Per-system market state. NPC demand drives the substrate — players respond to and perturb it.

| Field | Type | Notes |
|-------|------|-------|
| system_id | Uuid | Which system |
| orders | Vec\<MarketOrder\> | Active buy/sell orders |
| price_history | Vec\<PricePoint\> | Historical prices |
| npc_demand | Vec\<DemandSignal\> | NPC consumption needs |
| supply_chain_status | Vec\<SupplyChainLink\> | Supply routes |
| last_updated | DateTime\<Utc\> | Last tick update |

### Commodity

24 commodities across 5 categories:

**Raw**: IronOre, TitaniumOre, RareEarths, CrystallineCompounds, Helium3, Deuterium, Ice, OrganicCompounds
**Refined**: SteelPlating, TitaniumAlloy, FusionCells, Electronics, AdvancedComposites
**Consumer**: Food, Medicine, LuxuryGoods, Colonists
**Military**: Ammunition, WeaponComponents, ShieldGenerators
**Contraband**: Narcotics, StolenGoods, WeaponsGrade, ClassifiedData

Derives Hash for use as HashMap keys in price lookups.

### MarketOrder

Buy/sell orders with price, quantity, expiry, and fill tracking.

### DemandSignal / DemandSource

NPC demand generated by population consumption and industrial needs — not player activity. 7 sources: Population, Military, Industrial, TradeRoute, Event, Faction, Player. Urgency (f32) affects price premium.

### SupplyChainLink

One leg of a supply chain. Disruption is a real mechanic — cutting a supply chain cascades through the economy.

### EconomicStatus

7 states: Booming, Stable, Recession, Depression, Famine, Blockaded, Rebuilding.

---

## Design Decisions

**UUIDv7**: Time-ordered identifiers. Natural chronological ordering without requiring secondary indexes on timestamps.

**f32 for stats, f64 for coordinates**: Game stats (0–1 ranges) don't need f64 precision. Spatial coordinates use f64 because AU-scale positions accumulate floating point error at f32.

**serde_json::Value for flexible data**: Decision context and chronicle event data use untyped JSON. This allows the event system to evolve without schema migrations for every new event field.

**String-keyed stat modifiers**: StatModifier uses `stat: String` rather than an enum. New stats can be introduced without changing the modification schema.

**Separate Engagement from Chronicle**: Engagements are mutable during resolution. Chronicle entries are immutable records generated after resolution. They reference each other via UUIDs but have independent lifecycles.

**Relationship as history, not number**: FactionReputation and CrewRelationship both track event histories. The current standing is derived from history, not stored as an independent mutable value. This makes every relationship change attributable and auditable.
