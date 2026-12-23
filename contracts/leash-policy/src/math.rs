use soroban_sdk::{panic_with_error, Env, Vec};

use crate::errors::LeashError;

pub fn bounded_add(e: &Env, a: i128, b: i128) -> i128 {
    let Some(v) = a.checked_add(b) else {
        panic_with_error!(e, LeashError::Overflow);
    };
    v
}

pub const USD_SCALE_DECIMALS: u32 = 7;

pub fn amount_to_usd(
    e: &Env,
    amount: i128,
    token_decimals: u32,
    price: i128,
    oracle_decimals: u32,
) -> i128 {
    if amount < 0 || price <= 0 {
        panic_with_error!(e, LeashError::InvalidConfig);
    }
    let token_scale = pow10(e, token_decimals);
    let oracle_scale = pow10(e, oracle_decimals);
    let usd_scale = pow10(e, USD_SCALE_DECIMALS);
    let numer = amount
        .checked_mul(price)
        .unwrap_or_else(|| panic_with_error!(e, LeashError::Overflow))
        .checked_mul(usd_scale)
        .unwrap_or_else(|| panic_with_error!(e, LeashError::Overflow));
    let denom = token_scale
        .checked_mul(oracle_scale)
        .unwrap_or_else(|| panic_with_error!(e, LeashError::Overflow));
    if denom <= 0 {
        panic_with_error!(e, LeashError::InvalidConfig);
    }
    numer / denom
}

pub fn pow10(e: &Env, decimals: u32) -> i128 {
    let mut out: i128 = 1;
    let mut i = 0;
    while i < decimals {
        out = out
            .checked_mul(10)
            .unwrap_or_else(|| panic_with_error!(e, LeashError::Overflow));
        i += 1;
    }
    out
}

pub fn median_i128(e: &Env, values: &Vec<i128>) -> Option<i128> {
    if values.is_empty() {
        return None;
    }
    let mut sorted: Vec<i128> = Vec::new(e);
    let mut i = 0;
    while i < values.len() {
        let v = values.get(i).unwrap();
        let mut inserted = false;
        let mut j = 0;
        let mut next: Vec<i128> = Vec::new(e);
        while j < sorted.len() {
            let cur = sorted.get(j).unwrap();
            if !inserted && v <= cur {
                next.push_back(v);
                inserted = true;
            }
            next.push_back(cur);
            j += 1;
        }
        if !inserted {
            next.push_back(v);
        }
        sorted = next;
        i += 1;
    }
    let mid = sorted.len() / 2;
    if sorted.len() % 2 == 1 {
        sorted.get(mid)
    } else {
        let a = sorted.get(mid - 1).unwrap();
        let b = sorted.get(mid).unwrap();
        Some((a + b) / 2)
    }
}

pub fn exceeded_price_jump_bps(baseline_unit: i128, current_unit: i128, max_bps: u32) -> bool {
    if baseline_unit <= 0 || current_unit <= 0 {
        return true;
    }
    let diff = if current_unit > baseline_unit {
        current_unit - baseline_unit
    } else {
        baseline_unit - current_unit
    };
    let bps = (diff.saturating_mul(10_000i128)) / baseline_unit.max(1);
    bps > max_bps as i128
}
