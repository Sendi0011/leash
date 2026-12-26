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

pub fn divergence_exceeded_bps(
    e: &crate::Env,
    prices: &soroban_sdk::Vec<i128>,
    med: i128,
    max_bps: u32,
) -> bool {
    let mut i = 0;
    while i < prices.len() {
        let px = prices.get(i).unwrap();
        let diff = if px > med { px - med } else { med - px };
        let bps = (diff.saturating_mul(10_000i128)) / med.max(1);
        if bps > max_bps as i128 {
            return true;
        }
        i += 1;
    }
    let _ = e;
    false
}

#[cfg(test)]
mod tests {
    extern crate std;
    use super::divergence_exceeded_bps;
    use leash_core::oracle_divergence_exceeded_bps as core_divergence;
    use soroban_sdk::{Env, Vec};

    #[test]
    fn divergence_matches_core() {
        let e = Env::default();
        let prices = [1i128, 100, 105, 110, 200];
        let medians = [1i128, 100, 105];
        let bps_values = [0u32, 100, 500, 10_000];
        for med in medians {
            for bps in bps_values {
                let contract_vec: Vec<i128> = Vec::from_slice(&e, &prices);
                assert_eq!(
                    divergence_exceeded_bps(&e, &contract_vec, med, bps),
                    core_divergence(&prices, med, bps),
                    "med={med},bps={bps}"
                );
            }
        }
    }
}
