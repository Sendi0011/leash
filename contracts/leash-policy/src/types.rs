use soroban_sdk::{contracttype, Address, Bytes, BytesN, Map, String, Symbol, Vec};

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum OracleAsset {
    Stellar(Address),
    Other(Symbol),
}

#[contracttype]
#[derive(Clone, Debug)]
pub struct OracleSource {
    pub contract: Address,
    pub max_age_ledgers: u32,
}

#[contracttype]
#[derive(Clone, Debug)]
pub struct AssetConfig {
    pub enabled: bool,
    pub is_stable_usd: bool,
    pub token_decimals: u32,
    pub oracle_decimals: u32,
    pub oracle_asset: OracleAsset,
}

#[contracttype]
#[derive(Clone, Debug)]
pub struct MerchantConfig {
    pub allowed: bool,
    pub is_new: bool,
}

#[contracttype]
#[derive(Clone, Debug)]
pub struct InstallParams {
    pub paused: bool,
    pub per_tx_cap_usd: i128,
    pub new_merchant_daily_cap_usd: i128,
    pub daily_budget_usd: i128,
    pub daily_budget_window_ledgers: u32,
    pub velocity_window_ledgers: u32,
    pub velocity_max_txs: u32,
    pub price_jump_bps: u32,
    pub stable_depeg_bps: u32,
    pub max_oracle_age_ledgers: u32,
    pub max_oracle_divergence_bps: u32,
    pub oracle_sources: Vec<OracleSource>,
    pub assets: Map<Address, AssetConfig>,
    pub merchants: Map<Address, MerchantConfig>,
}

#[contracttype]
#[derive(Clone, Debug)]
pub struct PolicyState {
    pub daily_window_start: u32,
    pub daily_window_ledgers: u32,
    pub daily_spent_usd: i128,
    pub daily_tx_count: u32,
    pub velocity_bucket_start: u32,
    pub velocity_count: u32,
    pub has_baseline: bool,
    pub baseline_amount: i128,
    pub baseline_usd_value: i128,
    pub initialized: bool,
}

#[contracttype]
#[derive(Clone, Debug)]
pub struct PolicyRecord {
    pub params: InstallParams,
    pub state: PolicyState,
}

#[contracttype]
#[derive(Clone, Debug)]
pub struct PriceData {
    pub price: i128,
    pub timestamp: u64,
}

// OZ-compatible shapes (field names/types must match for XDR ABI).
#[contracttype]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ContextRuleType {
    Default,
    CallContract(Address),
    CreateContract(BytesN<32>),
    CreateContractExternalRef(Address, String),
}

#[contracttype]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Signer {
    Delegated(Address),
    External(Address, Bytes),
}

#[contracttype]
#[derive(Clone, Debug, PartialEq)]
pub struct ContextRule {
    pub id: u32,
    pub context_type: ContextRuleType,
    pub name: String,
    pub signers: Vec<Signer>,
    pub signer_ids: Vec<u32>,
    pub policies: Vec<Address>,
    pub policy_ids: Vec<u32>,
    pub valid_until: Option<u32>,
}
