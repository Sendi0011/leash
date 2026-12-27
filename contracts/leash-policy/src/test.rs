#![cfg(test)]

extern crate std;

use soroban_sdk::{
    auth::CreateContractHostFnContext,
    contract, contractimpl,
    testutils::{Address as _, Ledger},
    Address, BytesN, ContractExecutable, Env, Error, IntoVal, Map, Symbol, Vec,
};

use crate::errors::LeashError;
use crate::storage::policy_key;
use crate::types::{
    AssetConfig, ContextRule, ContextRuleType, InstallParams, MerchantConfig, OracleAsset,
    OracleSource, PriceData, Signer,
};
use crate::{LeashPolicy, LeashPolicyClient};

#[contract]
struct MockOracle;

#[contractimpl]
impl MockOracle {
    pub fn lastprice(_e: Env, _asset: OracleAsset) -> PriceData {
        PriceData {
            price: 100_000_000,
            timestamp: 1_000,
        }
    }
}

fn rule(e: &Env) -> ContextRule {
    ContextRule {
        id: 1,
        context_type: ContextRuleType::Default,
        name: soroban_sdk::String::from_str(e, "pay"),
        signers: Vec::new(e),
        signer_ids: Vec::new(e),
        policies: Vec::new(e),
        policy_ids: Vec::new(e),
        valid_until: None,
    }
}

fn authed_signers(e: &Env, smart_account: &Address) -> Vec<Signer> {
    let mut signers = Vec::new(e);
    signers.push_back(Signer::Delegated(smart_account.clone()));
    signers
}

#[contract]
struct StaleOracle;

#[contractimpl]
impl StaleOracle {
    pub fn lastprice(_e: Env, _asset: OracleAsset) -> PriceData {
        PriceData {
            price: 100_000_000,
            timestamp: 1,
        }
    }
}

#[contract]
struct DivergentOracle;

#[contractimpl]
impl DivergentOracle {
    pub fn lastprice(_e: Env, _asset: OracleAsset) -> PriceData {
        PriceData {
            price: 140_000_000,
            timestamp: 1_000,
        }
    }
}

fn setup_with_oracle(
    e: &Env,
    daily_budget_usd: i128,
    velocity_max_txs: u32,
    paused: bool,
    oracle_id: Address,
) -> (
    LeashPolicyClient<'_>,
    Address,
    Address,
    Address,
    ContextRule,
) {
    e.mock_all_auths();
    e.ledger().with_mut(|l| {
        l.timestamp = 10_000;
        l.sequence_number = 100;
    });

    let policy_id = e.register(LeashPolicy, ());
    let client = LeashPolicyClient::new(e, &policy_id);
    let smart_account = Address::generate(e);
    let token = Address::generate(e);
    let merchant = Address::generate(e);

    let mut assets: Map<Address, AssetConfig> = Map::new(e);
    assets.set(
        token.clone(),
        AssetConfig {
            enabled: true,
            is_stable_usd: false,
            token_decimals: 7,
            oracle_decimals: 8,
            oracle_asset: OracleAsset::Stellar(token.clone()),
        },
    );
    let mut merchants: Map<Address, MerchantConfig> = Map::new(e);
    merchants.set(
        merchant.clone(),
        MerchantConfig {
            allowed: true,
            is_new: false,
        },
    );
    let mut sources: Vec<OracleSource> = Vec::new(e);
    sources.push_back(OracleSource {
        contract: oracle_id,
        max_age_ledgers: 10,
    });

    let params = InstallParams {
        paused,
        per_tx_cap_usd: 10_000_000,
        new_merchant_daily_cap_usd: 1_000_000,
        daily_budget_usd,
        daily_budget_window_ledgers: 17_280,
        velocity_window_ledgers: 120,
        velocity_max_txs,
        price_jump_bps: 500,
        stable_depeg_bps: 100,
        max_oracle_age_ledgers: 10,
        max_oracle_divergence_bps: 100,
        oracle_sources: sources,
        assets,
        merchants,
    };

    let r = rule(e);
    client.install(&params, &r, &smart_account);
    (client, smart_account, token, merchant, r)
}

fn setup(
    e: &Env,
    daily_budget_usd: i128,
    velocity_max_txs: u32,
    paused: bool,
) -> (
    LeashPolicyClient<'_>,
    Address,
    Address,
    Address,
    ContextRule,
) {
    e.mock_all_auths();
    e.ledger().with_mut(|l| {
        l.timestamp = 1_010;
        l.sequence_number = 100;
    });

    let policy_id = e.register(LeashPolicy, ());
    let client = LeashPolicyClient::new(e, &policy_id);
    let smart_account = Address::generate(e);
    let token = Address::generate(e);
    let merchant = Address::generate(e);
    let oracle = e.register(MockOracle, ());

    let mut assets: Map<Address, AssetConfig> = Map::new(e);
    assets.set(
        token.clone(),
        AssetConfig {
            enabled: true,
            is_stable_usd: false,
            token_decimals: 7,
            oracle_decimals: 8,
            oracle_asset: OracleAsset::Stellar(token.clone()),
        },
    );
    let mut merchants: Map<Address, MerchantConfig> = Map::new(e);
    merchants.set(
        merchant.clone(),
        MerchantConfig {
            allowed: true,
            is_new: false,
        },
    );
    let mut sources: Vec<OracleSource> = Vec::new(e);
    sources.push_back(OracleSource {
        contract: oracle,
        max_age_ledgers: 1000,
    });

    let params = InstallParams {
        paused,
        per_tx_cap_usd: 10_000_000,
        new_merchant_daily_cap_usd: 1_000_000,
        daily_budget_usd,
        daily_budget_window_ledgers: 17_280,
        velocity_window_ledgers: 120,
        velocity_max_txs,
        price_jump_bps: 500,
        stable_depeg_bps: 100,
        max_oracle_age_ledgers: 1000,
        max_oracle_divergence_bps: 100,
        oracle_sources: sources,
        assets,
        merchants,
    };

    let r = rule(e);
    client.install(&params, &r, &smart_account);
    (client, smart_account, token, merchant, r)
}

fn transfer_ctx(
    e: &Env,
    token: &Address,
    from: &Address,
    to: &Address,
    amount: i128,
) -> soroban_sdk::auth::Context {
    soroban_sdk::auth::Context::Contract(soroban_sdk::auth::ContractContext {
        contract: token.clone(),
        fn_name: Symbol::new(e, "transfer"),
        args: (from.clone(), to.clone(), amount).into_val(e),
    })
}

#[test]
fn allows_transfer_within_limits() {
    let e = Env::default();
    let (client, smart_account, token, merchant, r) = setup(&e, 20_000_000, 10, false);
    let ctx = transfer_ctx(&e, &token, &smart_account, &merchant, 1_000_000i128);
    let signers = authed_signers(&e, &smart_account);
    client.enforce(&ctx, &signers, &r, &smart_account);
}

#[test]
fn denies_unallowlisted_merchant() {
    let e = Env::default();
    let (client, smart_account, token, _merchant, r) = setup(&e, 20_000_000, 10, false);
    let bad = Address::generate(&e);
    let ctx = transfer_ctx(&e, &token, &smart_account, &bad, 1_000_000i128);
    let signers = authed_signers(&e, &smart_account);
    let err = client
        .try_enforce(&ctx, &signers, &r, &smart_account)
        .unwrap_err()
        .unwrap();
    assert_eq!(err, LeashError::MerchantNotAllowed.into());
}

#[test]
fn denies_when_paused() {
    let e = Env::default();
    let (client, smart_account, token, merchant, r) = setup(&e, 20_000_000, 10, true);
    let ctx = transfer_ctx(&e, &token, &smart_account, &merchant, 1_000_000i128);
    let signers = authed_signers(&e, &smart_account);
    let err = client
        .try_enforce(&ctx, &signers, &r, &smart_account)
        .unwrap_err()
        .unwrap();
    assert_eq!(err, LeashError::Paused.into());
}

#[test]
fn denies_over_per_tx_cap() {
    let e = Env::default();
    let (client, smart_account, token, merchant, r) = setup(&e, 100_000_000, 10, false);
    // 20 tokens at $1 => $20, cap is $10.
    let ctx = transfer_ctx(&e, &token, &smart_account, &merchant, 20_000_000i128);
    let signers = authed_signers(&e, &smart_account);
    let err = client
        .try_enforce(&ctx, &signers, &r, &smart_account)
        .unwrap_err()
        .unwrap();
    assert_eq!(err, LeashError::ExceedsPerTxCap.into());
}

#[test]
fn denies_budget_exceeded() {
    let e = Env::default();
    let (client, smart_account, token, merchant, r) = setup(&e, 10_000_000, 10, false);
    let signers = authed_signers(&e, &smart_account);
    let ctx = transfer_ctx(&e, &token, &smart_account, &merchant, 10_000_000i128);
    client.enforce(&ctx, &signers, &r, &smart_account);
    e.ledger().with_mut(|l| {
        l.sequence_number = 110;
        l.timestamp = 1_060;
    });
    let err = client
        .try_enforce(&ctx, &signers, &r, &smart_account)
        .unwrap_err()
        .unwrap();
    assert_eq!(err, LeashError::BudgetExceeded.into());
}

#[test]
fn denies_velocity_exceeded() {
    let e = Env::default();
    let (client, smart_account, token, merchant, r) = setup(&e, 100_000_000, 1, false);
    let signers = authed_signers(&e, &smart_account);
    let ctx = transfer_ctx(&e, &token, &smart_account, &merchant, 1_000_000i128);
    client.enforce(&ctx, &signers, &r, &smart_account);
    e.ledger().with_mut(|l| {
        l.sequence_number = 110;
        l.timestamp = 1_060;
    });
    let err = client
        .try_enforce(&ctx, &signers, &r, &smart_account)
        .unwrap_err()
        .unwrap();
    assert_eq!(err, LeashError::VelocityExceeded.into());
}

#[test]
fn denies_stale_oracle() {
    let e = Env::default();
    let oracle = e.register(StaleOracle, ());
    let (client, smart_account, token, merchant, r) =
        setup_with_oracle(&e, 100_000_000, 10, false, oracle);
    let ctx = transfer_ctx(&e, &token, &smart_account, &merchant, 1_000_000i128);
    let signers = authed_signers(&e, &smart_account);
    let err = client
        .try_enforce(&ctx, &signers, &r, &smart_account)
        .unwrap_err()
        .unwrap();
    assert_eq!(err, LeashError::OracleStale.into());
}

#[test]
fn denies_divergent_oracle() {
    let e = Env::default();
    let ok_oracle = e.register(MockOracle, ());
    let bad_oracle = e.register(DivergentOracle, ());
    let (client, smart_account, token, merchant, r) = setup(&e, 100_000_000, 10, false);
    let mut sources: Vec<OracleSource> = Vec::new(&e);
    sources.push_back(OracleSource {
        contract: ok_oracle,
        max_age_ledgers: 1000,
    });
    sources.push_back(OracleSource {
        contract: bad_oracle,
        max_age_ledgers: 1000,
    });
    let mut params = client.get_config(&smart_account, &r.id);
    params.oracle_sources = sources;
    client.uninstall(&r, &smart_account);
    client.install(&params, &r, &smart_account);
    let ctx = transfer_ctx(&e, &token, &smart_account, &merchant, 1_000_000i128);
    let signers = authed_signers(&e, &smart_account);
    let err = client
        .try_enforce(&ctx, &signers, &r, &smart_account)
        .unwrap_err()
        .unwrap();
    assert_eq!(err, LeashError::OracleDivergent.into());
}

#[test]
fn denies_unavailable_oracle() {
    let e = Env::default();
    let (client, smart_account, token, merchant, r) = setup(&e, 100_000_000, 10, false);
    let mut params = client.get_config(&smart_account, &r.id);
    params.oracle_sources = Vec::new(&e);
    client.uninstall(&r, &smart_account);
    client.install(&params, &r, &smart_account);
    let ctx = transfer_ctx(&e, &token, &smart_account, &merchant, 1_000_000i128);
    let signers = authed_signers(&e, &smart_account);
    let err = client
        .try_enforce(&ctx, &signers, &r, &smart_account)
        .unwrap_err()
        .unwrap();
    assert_eq!(err, LeashError::OracleUnavailable.into());
}

#[test]
fn denies_wrong_transfer_sender() {
    let e = Env::default();
    let (client, smart_account, token, merchant, r) = setup(&e, 20_000_000, 10, false);
    let other = Address::generate(&e);
    let ctx = transfer_ctx(&e, &token, &other, &merchant, 1_000_000i128);
    let signers = authed_signers(&e, &smart_account);
    let err = client
        .try_enforce(&ctx, &signers, &r, &smart_account)
        .unwrap_err()
        .unwrap();
    assert_eq!(err, LeashError::UnsupportedContext.into());
}

#[test]
fn denies_self_transfer() {
    let e = Env::default();
    let (client, smart_account, token, _merchant, r) = setup(&e, 20_000_000, 10, false);
    let ctx = transfer_ctx(&e, &token, &smart_account, &smart_account, 1_000_000i128);
    let signers = authed_signers(&e, &smart_account);
    let err = client
        .try_enforce(&ctx, &signers, &r, &smart_account)
        .unwrap_err()
        .unwrap();
    assert_eq!(err, LeashError::UnsupportedContext.into());
}

#[test]
fn denies_empty_authenticated_signers() {
    let e = Env::default();
    let (client, smart_account, token, merchant, r) = setup(&e, 20_000_000, 10, false);
    let ctx = transfer_ctx(&e, &token, &smart_account, &merchant, 1_000_000i128);
    let signers: Vec<Signer> = Vec::new(&e);
    let err = client
        .try_enforce(&ctx, &signers, &r, &smart_account)
        .unwrap_err()
        .unwrap();
    assert_eq!(err, LeashError::UnauthorizedSigner.into());
}

#[test]
fn denies_unknown_asset() {
    let e = Env::default();
    let (client, smart_account, _token, merchant, r) = setup(&e, 20_000_000, 10, false);
    let unknown = Address::generate(&e);
    let ctx = transfer_ctx(&e, &unknown, &smart_account, &merchant, 1_000_000i128);
    let signers = authed_signers(&e, &smart_account);
    let err = client
        .try_enforce(&ctx, &signers, &r, &smart_account)
        .unwrap_err()
        .unwrap();
    assert_eq!(err, LeashError::AssetNotAllowed.into());
}

#[test]
fn denies_not_installed() {
    let e = Env::default();
    e.mock_all_auths();
    let policy_id = e.register(LeashPolicy, ());
    let client = LeashPolicyClient::new(&e, &policy_id);
    let smart_account = Address::generate(&e);
    let token = Address::generate(&e);
    let merchant = Address::generate(&e);
    let r = rule(&e);
    let ctx = transfer_ctx(&e, &token, &smart_account, &merchant, 1_000_000i128);
    let signers = authed_signers(&e, &smart_account);
    let err = client
        .try_enforce(&ctx, &signers, &r, &smart_account)
        .unwrap_err()
        .unwrap();
    assert_eq!(err, LeashError::NotInstalled.into());
}

#[test]
fn denies_unsupported_context_function() {
    let e = Env::default();
    let (client, smart_account, token, merchant, r) = setup(&e, 20_000_000, 10, false);
    let ctx = soroban_sdk::auth::Context::Contract(soroban_sdk::auth::ContractContext {
        contract: token.clone(),
        fn_name: Symbol::new(&e, "approve"),
        args: (smart_account.clone(), merchant.clone(), 1_000_000i128).into_val(&e),
    });
    let signers = authed_signers(&e, &smart_account);
    let err = client
        .try_enforce(&ctx, &signers, &r, &smart_account)
        .unwrap_err()
        .unwrap();
    assert_eq!(err, LeashError::UnsupportedContext.into());
}

fn setup_pegged(
    e: &Env,
) -> (
    LeashPolicyClient<'_>,
    Address,
    Address,
    Address,
    ContextRule,
) {
    e.mock_all_auths();
    e.ledger().with_mut(|l| {
        l.timestamp = 1_010;
        l.sequence_number = 100;
    });

    let policy_id = e.register(LeashPolicy, ());
    let client = LeashPolicyClient::new(e, &policy_id);
    let smart_account = Address::generate(e);
    let token = Address::generate(e);
    let merchant = Address::generate(e);

    let mut assets: Map<Address, AssetConfig> = Map::new(e);
    assets.set(
        token.clone(),
        AssetConfig {
            enabled: true,
            is_stable_usd: true,
            token_decimals: 7,
            oracle_decimals: 7,
            oracle_asset: OracleAsset::Stellar(token.clone()),
        },
    );
    let mut merchants: Map<Address, MerchantConfig> = Map::new(e);
    merchants.set(
        merchant.clone(),
        MerchantConfig {
            allowed: true,
            is_new: false,
        },
    );

    let params = InstallParams {
        paused: false,
        per_tx_cap_usd: 100_000_000,
        new_merchant_daily_cap_usd: 1_000_000,
        daily_budget_usd: 500_000_000,
        daily_budget_window_ledgers: 17_280,
        velocity_window_ledgers: 120,
        velocity_max_txs: 10,
        price_jump_bps: 500,
        stable_depeg_bps: 100,
        max_oracle_age_ledgers: 100,
        max_oracle_divergence_bps: 100,
        oracle_sources: Vec::new(e),
        assets,
        merchants,
    };

    let r = rule(e);
    client.install(&params, &r, &smart_account);
    (client, smart_account, token, merchant, r)
}

#[test]
fn allows_usd_pegged_without_oracle() {
    let e = Env::default();
    let (client, smart_account, token, merchant, r) = setup_pegged(&e);
    let ctx = transfer_ctx(&e, &token, &smart_account, &merchant, 5_000_000i128);
    let signers = authed_signers(&e, &smart_account);
    client.enforce(&ctx, &signers, &r, &smart_account);
    assert_eq!(
        client.get_state(&smart_account, &r.id).daily_spent_usd,
        5_000_000
    );
}

#[test]
fn denies_price_jump_on_amount_spike() {
    let e = Env::default();
    let (client, smart_account, token, merchant, r) = setup_pegged(&e);
    let signers = authed_signers(&e, &smart_account);
    let small = transfer_ctx(&e, &token, &smart_account, &merchant, 5_000_000i128);
    client.enforce(&small, &signers, &r, &smart_account);
    let spike = transfer_ctx(&e, &token, &smart_account, &merchant, 50_000_000i128);
    let res = client.try_enforce(&spike, &signers, &r, &smart_account);
    assert_eq!(
        res,
        Err(Ok(Error::from_contract_error(LeashError::PriceJump as u32)))
    );
}

#[test]
fn ratchets_price_jump_baseline_on_accepted_payments() {
    let e = Env::default();
    let (client, smart_account, token, merchant, r) = setup_pegged(&e);
    let signers = authed_signers(&e, &smart_account);

    let first = transfer_ctx(&e, &token, &smart_account, &merchant, 5_000_000i128);
    client.enforce(&first, &signers, &r, &smart_account);
    assert_eq!(
        client.get_state(&smart_account, &r.id).baseline_usd_value,
        5_000_000
    );

    // +5% is within configured 500 bps and becomes the new baseline.
    let second = transfer_ctx(&e, &token, &smart_account, &merchant, 5_250_000i128);
    client.enforce(&second, &signers, &r, &smart_account);
    assert_eq!(
        client.get_state(&smart_account, &r.id).baseline_usd_value,
        5_250_000
    );

    // Next payment is checked against the ratcheted baseline (5_250_000 * 1.05 = 5_512_500).
    let denied = transfer_ctx(&e, &token, &smart_account, &merchant, 5_512_501i128);
    assert_eq!(
        client.try_enforce(&denied, &signers, &r, &smart_account),
        Err(Ok(LeashError::PriceJump.into()))
    );
    assert_eq!(
        client.get_state(&smart_account, &r.id).baseline_usd_value,
        5_250_000
    );
}

#[test]
fn denies_already_installed() {
    let e = Env::default();
    let (client, smart_account, _token, _merchant, r) = setup(&e, 20_000_000, 10, false);
    let params = client.get_config(&smart_account, &r.id);
    assert_eq!(
        client.try_install(&params, &r, &smart_account),
        Err(Ok(LeashError::AlreadyInstalled.into()))
    );
}

#[test]
fn denies_unsupported_context_wrong_arg_count() {
    let e = Env::default();
    let (client, smart_account, token, merchant, r) = setup(&e, 20_000_000, 10, false);
    let signers = authed_signers(&e, &smart_account);
    let two_args = soroban_sdk::auth::Context::Contract(soroban_sdk::auth::ContractContext {
        contract: token.clone(),
        fn_name: Symbol::new(&e, "transfer"),
        args: (smart_account.clone(), merchant.clone()).into_val(&e),
    });
    assert_eq!(
        client.try_enforce(&two_args, &signers, &r, &smart_account),
        Err(Ok(LeashError::UnsupportedContext.into()))
    );
    let four_args = soroban_sdk::auth::Context::Contract(soroban_sdk::auth::ContractContext {
        contract: token,
        fn_name: Symbol::new(&e, "transfer"),
        args: (smart_account.clone(), merchant, 1_000_000i128, 2i128).into_val(&e),
    });
    assert_eq!(
        client.try_enforce(&four_args, &signers, &r, &smart_account),
        Err(Ok(LeashError::UnsupportedContext.into()))
    );
}

#[test]
fn denies_unsupported_context_non_contract() {
    let e = Env::default();
    let (client, smart_account, _token, _merchant, r) = setup(&e, 20_000_000, 10, false);
    let ctx = soroban_sdk::auth::Context::CreateContractHostFn(CreateContractHostFnContext {
        executable: ContractExecutable::Wasm(BytesN::from_array(&e, &[0u8; 32])),
        salt: BytesN::from_array(&e, &[0u8; 32]),
    });
    let signers = authed_signers(&e, &smart_account);
    assert_eq!(
        client.try_enforce(&ctx, &signers, &r, &smart_account),
        Err(Ok(LeashError::UnsupportedContext.into()))
    );
}

#[test]
fn denies_invalid_config_on_install() {
    let e = Env::default();
    let (client, smart_account, _token, _merchant, r) = setup(&e, 20_000_000, 10, false);
    let mut params = client.get_config(&smart_account, &r.id);
    params.per_tx_cap_usd = 0;
    client.uninstall(&r, &smart_account);
    assert_eq!(
        client.try_install(&params, &r, &smart_account),
        Err(Ok(LeashError::InvalidConfig.into()))
    );
}

#[test]
fn denies_invalid_config_on_nonpositive_amount() {
    let e = Env::default();
    let (client, smart_account, token, merchant, r) = setup(&e, 20_000_000, 10, false);
    let ctx = transfer_ctx(&e, &token, &smart_account, &merchant, 0i128);
    let signers = authed_signers(&e, &smart_account);
    assert_eq!(
        client.try_enforce(&ctx, &signers, &r, &smart_account),
        Err(Ok(LeashError::InvalidConfig.into()))
    );
}

#[test]
fn denies_overflow_on_amount_conversion() {
    let e = Env::default();
    let (client, smart_account, token, merchant, r) = setup_pegged(&e);
    let ctx = transfer_ctx(&e, &token, &smart_account, &merchant, i128::MAX);
    let signers = authed_signers(&e, &smart_account);
    assert_eq!(
        client.try_enforce(&ctx, &signers, &r, &smart_account),
        Err(Ok(LeashError::Overflow.into()))
    );
}

#[test]
fn denies_when_policy_state_missing() {
    let e = Env::default();
    let (client, smart_account, token, merchant, r) = setup(&e, 20_000_000, 10, false);
    let key = policy_key(&smart_account, &r.id);
    e.as_contract(&client.address, || {
        e.storage().persistent().remove(&key);
    });
    let ctx = transfer_ctx(&e, &token, &smart_account, &merchant, 1_000_000i128);
    let signers = authed_signers(&e, &smart_account);
    assert_eq!(
        client.try_enforce(&ctx, &signers, &r, &smart_account),
        Err(Ok(LeashError::NotInstalled.into()))
    );
}

#[test]
fn denies_when_policy_state_expired() {
    let e = Env::default();
    let (client, smart_account, token, merchant, r) = setup(&e, 20_000_000, 10, false);
    let key = policy_key(&smart_account, &r.id);
    let ttl = e.as_contract(&client.address, || {
        use soroban_sdk::testutils::storage::Persistent as _;
        e.storage().persistent().get_ttl(&key)
    });
    e.ledger()
        .set_sequence_number(e.ledger().sequence() + ttl + 1);
    e.as_contract(&client.address, || {
        e.storage().persistent().remove(&key);
    });
    let ctx = transfer_ctx(&e, &token, &smart_account, &merchant, 1_000_000i128);
    let signers = authed_signers(&e, &smart_account);
    assert_eq!(
        client.try_enforce(&ctx, &signers, &r, &smart_account),
        Err(Ok(LeashError::NotInstalled.into()))
    );
}
