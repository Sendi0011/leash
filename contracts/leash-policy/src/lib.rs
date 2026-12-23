#![no_std]
//! Leash spending policy for smart-account context-rule enforcement.
//! Interface mirrors OpenZeppelin Policy lifecycle (install/enforce/uninstall).
//! Source of truth: ARCHITECTURE.md and docs/contract-interface.md.

mod errors;
mod events;
mod math;
mod oracle;
mod storage;
mod types;

#[cfg(test)]
mod test;

use soroban_sdk::{
    auth::{Context, ContractContext},
    contract, contractimpl, panic_with_error, Address, Env, Symbol, TryFromVal, Vec,
};

use crate::errors::LeashError;
use crate::events::{ConfigUpdated, PaymentEnforced, PolicyInstalled, PolicyUninstalled};
use crate::math::{amount_to_usd, bounded_add, exceeded_price_jump_bps, median_i128};
use crate::storage::*;
use crate::types::*;

#[contract]
pub struct LeashPolicy;

#[contractimpl]
impl LeashPolicy {
    pub fn install(
        e: Env,
        install_params: InstallParams,
        context_rule: ContextRule,
        smart_account: Address,
    ) {
        smart_account.require_auth();
        let key = policy_key(&smart_account, &context_rule.id);
        if e.storage().persistent().has(&key) {
            panic_with_error!(&e, LeashError::AlreadyInstalled);
        }
        validate_install(&e, &install_params);
        let state = PolicyState {
            daily_window_start: 0,
            daily_window_ledgers: install_params.daily_budget_window_ledgers,
            daily_spent_usd: 0,
            daily_tx_count: 0,
            velocity_bucket_start: 0,
            velocity_count: 0,
            has_baseline: false,
            baseline_amount: 0,
            baseline_usd_value: 0,
            initialized: false,
        };
        let rec = PolicyRecord {
            params: install_params,
            state,
        };
        set_record(&e, &smart_account, &context_rule.id, &rec);
        bump_instance_ttl(&e);
        PolicyInstalled {
            smart_account,
            context_rule_id: context_rule.id,
        }
        .publish(&e);
    }

    pub fn enforce(
        e: Env,
        context: Context,
        _authenticated_signers: Vec<Signer>,
        context_rule: ContextRule,
        smart_account: Address,
    ) {
        smart_account.require_auth();
        let mut rec = get_record(&e, &smart_account, &context_rule.id);
        let params = rec.params.clone();

        if params.paused {
            panic_with_error!(&e, LeashError::Paused);
        }

        let payment = decode_transfer(&e, &context);
        let asset = params
            .assets
            .get(payment.token.clone())
            .unwrap_or_else(|| panic_with_error!(&e, LeashError::AssetNotAllowed));
        if !asset.enabled {
            panic_with_error!(&e, LeashError::AssetNotAllowed);
        }
        let merchant = params
            .merchants
            .get(payment.merchant.clone())
            .unwrap_or_else(|| panic_with_error!(&e, LeashError::MerchantNotAllowed));
        if !merchant.allowed {
            panic_with_error!(&e, LeashError::MerchantNotAllowed);
        }

        let mut state = rec.state.clone();
        check_velocity(&e, &params, &mut state);

        let usd_value = evaluate_usd(&e, &params, &asset, payment.amount);
        let cap = if merchant.is_new && params.new_merchant_daily_cap_usd > 0 {
            min_i128(params.per_tx_cap_usd, params.new_merchant_daily_cap_usd)
        } else {
            params.per_tx_cap_usd
        };
        if usd_value > cap {
            panic_with_error!(&e, LeashError::ExceedsPerTxCap);
        }

        check_price_jump(&e, &params, &mut state, usd_value, payment.amount);
        let daily_spent = roll_budget(&e, &params, &mut state);
        let next_spent = bounded_add(&e, daily_spent, usd_value);
        if next_spent > params.daily_budget_usd {
            panic_with_error!(&e, LeashError::BudgetExceeded);
        }
        state.daily_spent_usd = next_spent;
        state.daily_tx_count = state.daily_tx_count.saturating_add(1);
        commit_velocity(&mut state);
        state.initialized = true;

        rec.state = state.clone();
        set_record(&e, &smart_account, &context_rule.id, &rec);
        PaymentEnforced {
            smart_account,
            context_rule_id: context_rule.id,
            token: payment.token,
            merchant: payment.merchant,
            amount: payment.amount,
            usd_value,
            budget_remaining: params.daily_budget_usd - state.daily_spent_usd,
        }
        .publish(&e);
    }

    pub fn uninstall(e: Env, context_rule: ContextRule, smart_account: Address) {
        smart_account.require_auth();
        let key = policy_key(&smart_account, &context_rule.id);
        if !e.storage().persistent().has(&key) {
            panic_with_error!(&e, LeashError::NotInstalled);
        }
        remove_state(&e, &smart_account, &context_rule.id);
        PolicyUninstalled {
            smart_account,
            context_rule_id: context_rule.id,
        }
        .publish(&e);
    }

    pub fn get_state(e: Env, smart_account: Address, context_rule_id: u32) -> PolicyState {
        storage::get_state(&e, &smart_account, &context_rule_id)
    }

    pub fn get_config(e: Env, smart_account: Address, context_rule_id: u32) -> InstallParams {
        storage::get_config(&e, &smart_account, &context_rule_id)
    }

    pub fn set_paused(e: Env, context_rule_id: u32, paused: bool, smart_account: Address) {
        smart_account.require_auth();
        let mut rec = get_record(&e, &smart_account, &context_rule_id);
        rec.params.paused = paused;
        set_record(&e, &smart_account, &context_rule_id, &rec);
        ConfigUpdated {
            smart_account,
            context_rule_id,
            field: Symbol::new(&e, "paused"),
        }
        .publish(&e);
    }

    pub fn set_asset(
        e: Env,
        context_rule_id: u32,
        token: Address,
        config: AssetConfig,
        smart_account: Address,
    ) {
        smart_account.require_auth();
        let mut rec = get_record(&e, &smart_account, &context_rule_id);
        rec.params.assets.set(token, config);
        set_record(&e, &smart_account, &context_rule_id, &rec);
        ConfigUpdated {
            smart_account,
            context_rule_id,
            field: Symbol::new(&e, "asset"),
        }
        .publish(&e);
    }

    pub fn set_merchant(
        e: Env,
        context_rule_id: u32,
        merchant: Address,
        config: MerchantConfig,
        smart_account: Address,
    ) {
        smart_account.require_auth();
        let mut rec = get_record(&e, &smart_account, &context_rule_id);
        rec.params.merchants.set(merchant, config);
        set_record(&e, &smart_account, &context_rule_id, &rec);
        ConfigUpdated {
            smart_account,
            context_rule_id,
            field: Symbol::new(&e, "merchant"),
        }
        .publish(&e);
    }

    pub fn set_limits(
        e: Env,
        context_rule_id: u32,
        per_tx_cap_usd: i128,
        new_merchant_daily_cap_usd: i128,
        daily_budget_usd: i128,
        smart_account: Address,
    ) {
        smart_account.require_auth();
        let mut rec = get_record(&e, &smart_account, &context_rule_id);
        rec.params.per_tx_cap_usd = per_tx_cap_usd;
        rec.params.new_merchant_daily_cap_usd = new_merchant_daily_cap_usd;
        rec.params.daily_budget_usd = daily_budget_usd;
        validate_install(&e, &rec.params);
        set_record(&e, &smart_account, &context_rule_id, &rec);
        ConfigUpdated {
            smart_account,
            context_rule_id,
            field: Symbol::new(&e, "limits"),
        }
        .publish(&e);
    }

    pub fn set_oracle(
        e: Env,
        context_rule_id: u32,
        oracle_sources: Vec<OracleSource>,
        max_oracle_age_ledgers: u32,
        max_oracle_divergence_bps: u32,
        stable_depeg_bps: u32,
        smart_account: Address,
    ) {
        smart_account.require_auth();
        let mut rec = get_record(&e, &smart_account, &context_rule_id);
        rec.params.oracle_sources = oracle_sources;
        rec.params.max_oracle_age_ledgers = max_oracle_age_ledgers;
        rec.params.max_oracle_divergence_bps = max_oracle_divergence_bps;
        rec.params.stable_depeg_bps = stable_depeg_bps;
        validate_install(&e, &rec.params);
        set_record(&e, &smart_account, &context_rule_id, &rec);
        ConfigUpdated {
            smart_account,
            context_rule_id,
            field: Symbol::new(&e, "oracle"),
        }
        .publish(&e);
    }

    pub fn set_velocity(
        e: Env,
        context_rule_id: u32,
        velocity_window_ledgers: u32,
        velocity_max_txs: u32,
        smart_account: Address,
    ) {
        smart_account.require_auth();
        let mut rec = get_record(&e, &smart_account, &context_rule_id);
        rec.params.velocity_window_ledgers = velocity_window_ledgers;
        rec.params.velocity_max_txs = velocity_max_txs;
        validate_install(&e, &rec.params);
        set_record(&e, &smart_account, &context_rule_id, &rec);
        ConfigUpdated {
            smart_account,
            context_rule_id,
            field: Symbol::new(&e, "velocity"),
        }
        .publish(&e);
    }
}

struct Payment {
    token: Address,
    merchant: Address,
    amount: i128,
}

fn decode_transfer(e: &Env, context: &Context) -> Payment {
    let cc: &ContractContext = match context {
        Context::Contract(c) => c,
        _ => panic_with_error!(e, LeashError::UnsupportedContext),
    };
    if cc.fn_name != Symbol::new(e, "transfer") {
        panic_with_error!(e, LeashError::UnsupportedContext);
    }
    if cc.args.len() != 3 {
        panic_with_error!(e, LeashError::UnsupportedContext);
    }
    let _from = Address::try_from_val(e, &cc.args.get(0).unwrap())
        .unwrap_or_else(|_| panic_with_error!(e, LeashError::UnsupportedContext));
    let to = Address::try_from_val(e, &cc.args.get(1).unwrap())
        .unwrap_or_else(|_| panic_with_error!(e, LeashError::UnsupportedContext));
    let amount = i128::try_from_val(e, &cc.args.get(2).unwrap())
        .unwrap_or_else(|_| panic_with_error!(e, LeashError::UnsupportedContext));
    if amount <= 0 {
        panic_with_error!(e, LeashError::InvalidConfig);
    }
    Payment {
        token: cc.contract.clone(),
        merchant: to,
        amount,
    }
}

fn validate_install(e: &Env, p: &InstallParams) {
    if p.per_tx_cap_usd <= 0
        || p.daily_budget_usd <= 0
        || p.per_tx_cap_usd > p.daily_budget_usd
        || p.velocity_window_ledgers == 0
        || p.velocity_max_txs == 0
        || p.daily_budget_window_ledgers == 0
    {
        panic_with_error!(e, LeashError::InvalidConfig);
    }
}

fn check_velocity(e: &Env, p: &InstallParams, s: &mut PolicyState) {
    let now = e.ledger().sequence();
    let w = p.velocity_window_ledgers;
    if w == 0 {
        panic_with_error!(e, LeashError::InvalidConfig);
    }
    let current_bucket = now / w;
    let stored_bucket = s.velocity_bucket_start / w;
    if !s.initialized || current_bucket != stored_bucket {
        s.velocity_bucket_start = current_bucket.saturating_mul(w);
        s.velocity_count = 0;
    }
    if s.velocity_count >= p.velocity_max_txs {
        panic_with_error!(e, LeashError::VelocityExceeded);
    }
}

fn commit_velocity(s: &mut PolicyState) {
    s.velocity_count = s.velocity_count.saturating_add(1);
}

fn roll_budget(e: &Env, p: &InstallParams, s: &mut PolicyState) -> i128 {
    let now = e.ledger().sequence();
    let w = p.daily_budget_window_ledgers;
    if w == 0 {
        panic_with_error!(e, LeashError::InvalidConfig);
    }
    if s.daily_window_ledgers != w {
        s.daily_window_ledgers = w;
    }
    let current = now / w;
    let start = s.daily_window_start / w;
    if !s.initialized || current != start {
        s.daily_window_start = current.saturating_mul(w);
        s.daily_spent_usd = 0;
        s.daily_tx_count = 0;
    }
    s.daily_spent_usd
}

fn evaluate_usd(e: &Env, p: &InstallParams, asset: &AssetConfig, amount: i128) -> i128 {
    if asset.is_stable_usd {
        let Some(price) = read_oracle_usd(e, p, asset) else {
            panic_with_error!(e, LeashError::OracleUnavailable);
        };
        let one = 10i128.pow(asset.oracle_decimals);
        let diff = if price > one {
            price - one
        } else {
            one - price
        };
        let bps = (diff.saturating_mul(10_000i128)) / one.max(1);
        if bps > p.stable_depeg_bps as i128 {
            panic_with_error!(e, LeashError::OracleDivergent);
        }
        return amount_to_usd(
            e,
            amount,
            asset.token_decimals,
            price,
            asset.oracle_decimals,
        );
    }
    let Some(price) = read_oracle_usd(e, p, asset) else {
        panic_with_error!(e, LeashError::OracleUnavailable);
    };
    amount_to_usd(
        e,
        amount,
        asset.token_decimals,
        price,
        asset.oracle_decimals,
    )
}

fn read_oracle_usd(e: &Env, p: &InstallParams, asset: &AssetConfig) -> Option<i128> {
    let mut prices: Vec<i128> = Vec::new(e);
    let now_ts = e.ledger().timestamp();
    for src in p.oracle_sources.iter() {
        if let Some(price_data) = oracle::read_source(e, &src, &asset.oracle_asset) {
            if let Some(px) =
                oracle::validate_freshness(&src, &price_data, p.max_oracle_age_ledgers, now_ts)
            {
                prices.push_back(px);
            }
        }
    }
    if prices.is_empty() {
        return None;
    }
    if p.oracle_sources.len() > 1 && prices.len() < 2 {
        return None;
    }
    let med = median_i128(e, &prices)?;
    if prices.len() > 1 {
        let mut i = 0;
        while i < prices.len() {
            let px = prices.get(i).unwrap();
            let diff = if px > med { px - med } else { med - px };
            let bps = (diff.saturating_mul(10_000i128)) / med.max(1);
            if bps > p.max_oracle_divergence_bps as i128 {
                panic_with_error!(e, LeashError::OracleDivergent);
            }
            i += 1;
        }
    }
    Some(med)
}

fn check_price_jump(
    e: &Env,
    p: &InstallParams,
    s: &mut PolicyState,
    usd_value: i128,
    amount: i128,
) {
    if s.has_baseline {
        let baseline_unit = if s.baseline_amount > 0 {
            (s.baseline_usd_value.saturating_mul(10_000i128)) / s.baseline_amount.max(1)
        } else {
            0
        };
        let current_unit = if amount > 0 {
            (usd_value.saturating_mul(10_000i128)) / amount.max(1)
        } else {
            0
        };
        if exceeded_price_jump_bps(baseline_unit, current_unit, p.price_jump_bps) {
            panic_with_error!(e, LeashError::PriceJump);
        }
    }
    s.baseline_amount = amount;
    s.baseline_usd_value = usd_value;
    s.has_baseline = true;
    let _ = e;
}

fn min_i128(a: i128, b: i128) -> i128 {
    if a < b {
        a
    } else {
        b
    }
}
