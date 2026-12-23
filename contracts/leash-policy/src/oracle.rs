use soroban_sdk::{Env, IntoVal, Symbol, Val, Vec};

use crate::types::{OracleAsset, OracleSource, PriceData};

pub fn read_source(e: &Env, source: &OracleSource, asset: &OracleAsset) -> Option<PriceData> {
    let fn_name = Symbol::new(e, "lastprice");
    let mut args: Vec<Val> = Vec::new(e);
    args.push_back(asset.clone().into_val(e));
    let res = e.try_invoke_contract::<PriceData, soroban_sdk::InvokeError>(
        &source.contract,
        &fn_name,
        args,
    );
    match res {
        Ok(Ok(data)) => Some(data),
        _ => None,
    }
}

pub fn validate_freshness(
    _source: &OracleSource,
    data: &PriceData,
    max_age_ledgers: u32,
    now_ts: u64,
) -> Option<i128> {
    if data.price <= 0 {
        return None;
    }
    if max_age_ledgers == 0 {
        return Some(data.price);
    }
    // MVP freshness guard: compare oracle timestamp age to a ledger-count budget using
    // 5s/ledger as a conservative testnet approximation. Replace with ledger-indexed
    // freshness when oracle source metadata is wired (ADR-0004).
    if data.timestamp > now_ts {
        return None;
    }
    let age_secs = now_ts.saturating_sub(data.timestamp);
    let max_secs = (max_age_ledgers as u64).saturating_mul(5);
    if age_secs > max_secs {
        return None;
    }
    Some(data.price)
}
