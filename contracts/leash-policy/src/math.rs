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

pub fn max_after_bps(e: &Env, baseline: i128, max_bps: u32) -> i128 {
    let factor = 10_000i128
        .checked_add(max_bps as i128)
        .unwrap_or_else(|| panic_with_error!(e, LeashError::Overflow));
    baseline
        .checked_mul(factor)
        .unwrap_or_else(|| panic_with_error!(e, LeashError::Overflow))
        / 10_000i128
}

#[cfg(test)]
mod differential_tests {
    extern crate std;

    use std::any::Any;
    use std::boxed::Box;
    use std::panic::{catch_unwind, AssertUnwindSafe};
    use std::string::String;

    use leash_core::{
        amount_to_usd as core_amount_to_usd, exceeded_price_jump_bps, median as core_median,
        pow10 as core_pow10, DenyReason,
    };
    use soroban_sdk::{Env, Error, Vec};

    use crate::errors::LeashError;
    use crate::math::{amount_to_usd, bounded_add, max_after_bps, median_i128, pow10};

    fn panic_error(payload: Box<dyn Any + Send>) -> Error {
        if let Some(err) = payload.downcast_ref::<Error>() {
            return *err;
        }
        if let Some(boxed) = payload.downcast_ref::<Box<dyn Any + Send>>() {
            if let Some(err) = boxed.downcast_ref::<Error>() {
                return *err;
            }
        }
        if let Some(s) = payload.downcast_ref::<String>() {
            if let Some(code) = s
                .split("Error(Contract, #")
                .nth(1)
                .and_then(|rest| rest.split(')').next())
                .and_then(|num| num.parse::<u32>().ok())
            {
                return Error::from_contract_error(code);
            }
            std::panic::panic_any(s.clone());
        }
        if let Some(err) = payload.downcast_ref::<LeashError>() {
            return Error::from_contract_error(*err as u32);
        }
        std::panic::panic_any(payload)
    }

    fn core_to_contract(reason: DenyReason) -> Error {
        match reason {
            DenyReason::InvalidConfig => {
                Error::from_contract_error(LeashError::InvalidConfig as u32)
            }
            DenyReason::Overflow => Error::from_contract_error(LeashError::Overflow as u32),
            _ => Error::from_contract_error(LeashError::InvalidConfig as u32),
        }
    }

    #[test]
    fn pow10_matches_core() {
        let e = Env::default();
        let mut decimals = 0u32;
        while decimals < 41 {
            let core = core_pow10(decimals).map_err(core_to_contract);
            let contract =
                catch_unwind(AssertUnwindSafe(|| pow10(&e, decimals))).map_err(panic_error);
            assert_eq!(contract, core, "decimals={decimals}");
            decimals += 1;
        }
    }

    #[test]
    fn amount_to_usd_matches_core() {
        let e = Env::default();
        let amounts = [0i128, 1, 5_000_000, 12_500_000, 1_000_000_000, i128::MAX];
        let token_decimals = [0u32, 7, 18, 40];
        let prices = [1i128, 100_000_000, i128::MAX];
        let oracle_decimals = [0u32, 7, 8, 40];
        for amount in amounts {
            for td in token_decimals {
                for price in prices {
                    for od in oracle_decimals {
                        let core =
                            core_amount_to_usd(amount, td, price, od).map_err(core_to_contract);
                        let contract = catch_unwind(AssertUnwindSafe(|| {
                            amount_to_usd(&e, amount, td, price, od)
                        }))
                        .map_err(panic_error);
                        assert_eq!(
                            contract, core,
                            "amount={amount},td={td},price={price},od={od}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn bounded_add_matches_checked_add() {
        let e = Env::default();
        let vals = [i128::MIN, -1i128, 0, 1, i128::MAX];
        for a in vals {
            for b in vals {
                let contract =
                    catch_unwind(AssertUnwindSafe(|| bounded_add(&e, a, b))).map_err(panic_error);
                let expected = a
                    .checked_add(b)
                    .ok_or_else(|| Error::from_contract_error(LeashError::Overflow as u32));
                assert_eq!(contract, expected, "a={a},b={b}");
            }
        }
    }

    #[test]
    fn median_matches_core() {
        let e = Env::default();
        let vals = [
            -1_000i128, 0, 1, 2, 3, 10, 20, 30, 40, 100, 1_000, 1_000_000,
        ];
        let mut len = 0usize;
        while len <= vals.len() {
            let sample = &vals[..len];
            let mut core_input = std::vec![0i128; len];
            core_input.copy_from_slice(sample);
            let contract_vec: Vec<i128> = Vec::from_slice(&e, sample);
            assert_eq!(median_i128(&e, &contract_vec), core_median(&mut core_input));
            len += 1;
        }
    }

    #[test]
    fn price_jump_ceiling_is_at_least_as_strict_as_core() {
        let e = Env::default();
        let baselines = [1i128, 100, 10_001, 1_000_000, i128::MAX / 40_000];
        let bps_values = [0u32, 100, 500, 10_000, 20_000];
        assert_eq!(
            catch_unwind(AssertUnwindSafe(|| max_after_bps(&e, i128::MAX, 100)))
                .map_err(panic_error),
            Err(Error::from_contract_error(LeashError::Overflow as u32))
        );
        for baseline in baselines {
            for bps in bps_values {
                let ceiling = max_after_bps(&e, baseline, bps);
                let samples = [
                    baseline,
                    baseline.saturating_add(1),
                    ceiling.saturating_sub(1),
                    ceiling,
                    ceiling.saturating_add(1),
                ];
                for current in samples {
                    if current >= baseline && exceeded_price_jump_bps(baseline, current, bps) {
                        assert!(
                            current > ceiling,
                            "baseline={baseline},bps={bps},current={current}"
                        );
                    }
                }
            }
        }
    }
}
