#![no_std]

pub const USD_SCALE_DECIMALS: u32 = 7;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DenyReason {
    Paused,
    AssetNotAllowed,
    MerchantNotAllowed,
    VelocityExceeded,
    ExceedsPerTxCap,
    PriceJump,
    BudgetExceeded,
    OracleStale,
    OracleDivergent,
    OracleUnavailable,
    InvalidConfig,
    Overflow,
}

pub fn amount_to_usd(
    amount: i128,
    token_decimals: u32,
    price: i128,
    oracle_decimals: u32,
) -> Result<i128, DenyReason> {
    if amount < 0 || price <= 0 {
        return Err(DenyReason::InvalidConfig);
    }
    let token_scale = pow10(token_decimals)?;
    let oracle_scale = pow10(oracle_decimals)?;
    let usd_scale = pow10(USD_SCALE_DECIMALS)?;
    let numer = amount
        .checked_mul(price)
        .ok_or(DenyReason::Overflow)?
        .checked_mul(usd_scale)
        .ok_or(DenyReason::Overflow)?;
    let denom = token_scale
        .checked_mul(oracle_scale)
        .ok_or(DenyReason::Overflow)?;
    if denom <= 0 {
        return Err(DenyReason::InvalidConfig);
    }
    Ok(numer / denom)
}

pub fn pow10(decimals: u32) -> Result<i128, DenyReason> {
    let mut out: i128 = 1;
    let mut i = 0;
    while i < decimals {
        out = out.checked_mul(10).ok_or(DenyReason::Overflow)?;
        i += 1;
    }
    Ok(out)
}

pub fn median(values: &mut [i128]) -> Option<i128> {
    if values.is_empty() {
        return None;
    }
    values.sort_unstable();
    let mid = values.len() / 2;
    if values.len() % 2 == 1 {
        Some(values[mid])
    } else {
        Some((values[mid - 1] + values[mid]) / 2)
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
    let bps = diff.saturating_mul(10_000i128) / baseline_unit;
    bps > max_bps as i128
}

pub fn oracle_divergence_exceeded_bps(values: &[i128], med: i128, max_bps: u32) -> bool {
    if med <= 0 {
        return true;
    }
    let mut i = 0;
    while i < values.len() {
        let px = values[i];
        let diff = if px > med { px - med } else { med - px };
        let bps = diff.saturating_mul(10_000i128) / med;
        if bps > max_bps as i128 {
            return true;
        }
        i += 1;
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_usdc_amount_to_usd_scale() {
        let usd = amount_to_usd(12_500_000, 7, 100_000_000, 8).unwrap();
        assert_eq!(usd, 12_500_000);
    }

    #[test]
    fn converts_xlm_amount_to_usd_scale() {
        let usd = amount_to_usd(20_000_000, 7, 12_345_678, 8).unwrap();
        assert_eq!(usd, 2_469_135);
    }

    #[test]
    fn median_odd_and_even() {
        let mut odd = [3, 1, 2];
        assert_eq!(median(&mut odd), Some(2));
        let mut even = [10, 20, 30, 40];
        assert_eq!(median(&mut even), Some(25));
    }

    #[test]
    fn price_jump_fails_closed() {
        assert!(exceeded_price_jump_bps(100, 200, 500));
        assert!(exceeded_price_jump_bps(100, 130, 500));
        assert!(!exceeded_price_jump_bps(100, 104, 500));
        assert!(exceeded_price_jump_bps(0, 100, 500));
    }

    #[test]
    fn divergence_detected() {
        assert!(oracle_divergence_exceeded_bps(&[100, 130], 115, 500));
        assert!(!oracle_divergence_exceeded_bps(&[100, 102], 101, 500));
    }

    // Property-style deterministic tests (no external deps) for arithmetic invariants.
    #[test]
    fn property_median_is_within_bounds() {
        let mut seed: i128 = 1;
        let mut i = 0;
        while i < 200 {
            let mut vals = [0i128; 7];
            let mut j = 0;
            while j < vals.len() {
                seed = (seed * 1103515245 + 12345) % 1_000_000;
                vals[j] = seed;
                j += 1;
            }
            let mut sorted = vals;
            sorted.sort_unstable();
            let m = median(&mut vals).unwrap();
            assert!(m >= sorted[0]);
            assert!(m <= sorted[sorted.len() - 1]);
            i += 1;
        }
    }

    #[test]
    fn property_price_jump_monotonic_threshold() {
        let baseline = 10_000i128;
        let mut current = 10_000i128;
        while current <= 20_000 {
            let exceeded_10 = exceeded_price_jump_bps(baseline, current, 1000);
            let exceeded_50 = exceeded_price_jump_bps(baseline, current, 5000);
            if !exceeded_10 {
                assert!(!exceeded_50);
            }
            current += 17;
        }
    }

    #[test]
    fn property_amount_to_usd_non_negative_for_valid_inputs() {
        let mut amount: i128 = 0;
        while amount < 1_000_000_000 {
            let usd = amount_to_usd(amount, 7, 100_000_000, 8).unwrap();
            assert!(usd >= 0);
            amount += 3_333_333;
        }
    }
}
