#![no_main]

use leash_core::{amount_to_usd, exceeded_price_jump_bps, median, oracle_divergence_exceeded_bps};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: (i128, u32, i128, u32, i128, i128, u32)| {
    let (amount, token_decimals, price, oracle_decimals, a, b, bps) = data;
    let token_decimals = token_decimals % 19;
    let oracle_decimals = oracle_decimals % 19;
    let bps = bps % 20_001;

    let _ = amount_to_usd(amount, token_decimals, price, oracle_decimals);

    let mut vals = [a, b, price];
    if let Some(m) = median(&mut vals) {
        let min = *vals.iter().min().unwrap();
        let max = *vals.iter().max().unwrap();
        assert!(m >= min && m <= max);
    }

    let _ = exceeded_price_jump_bps(a.max(0), b.max(0), bps);
    let _ = oracle_divergence_exceeded_bps(&[a, b, price], a.max(1), bps);
});
