#![no_std]
//! Testnet-only mock SEP-40 price feed for Leash oracle-failure scenarios.
//! Not for production use. Price, timestamp, and availability are set by the test operator.

use soroban_sdk::{
    contract, contracterror, contractimpl, contracttype, panic_with_error, Address, Env, Symbol,
};

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum OracleAsset {
    Stellar(Address),
    Other(Symbol),
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PriceData {
    pub price: i128,
    pub timestamp: u64,
}

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum MockOracleError {
    Unavailable = 1,
}

#[contract]
pub struct LeashMockOracle;

#[contractimpl]
impl LeashMockOracle {
    pub fn set_price(e: Env, price: i128, timestamp: u64) {
        let data = PriceData { price, timestamp };
        e.storage().instance().set(&Symbol::new(&e, "price"), &data);
    }

    pub fn set_unavailable(e: Env, unavailable: bool) {
        e.storage()
            .instance()
            .set(&Symbol::new(&e, "unavailable"), &unavailable);
    }

    pub fn lastprice(e: Env, _asset: OracleAsset) -> PriceData {
        let unavailable: bool = e
            .storage()
            .instance()
            .get(&Symbol::new(&e, "unavailable"))
            .unwrap_or(false);
        if unavailable {
            panic_with_error!(&e, MockOracleError::Unavailable);
        }
        e.storage()
            .instance()
            .get(&Symbol::new(&e, "price"))
            .unwrap_or_else(|| panic_with_error!(&e, MockOracleError::Unavailable))
    }
}

#[cfg(test)]
mod test {
    extern crate std;

    use soroban_sdk::{Env, Symbol};

    use super::{LeashMockOracle, LeashMockOracleClient, OracleAsset};

    #[test]
    fn returns_configured_price_and_denies_when_unavailable() {
        let e = Env::default();
        let id = e.register(LeashMockOracle, ());
        let client = LeashMockOracleClient::new(&e, &id);
        let asset = OracleAsset::Other(Symbol::new(&e, "USDC"));
        client.set_price(&100_000_000, &1_000);
        let data = client.lastprice(&asset);
        assert_eq!(data.price, 100_000_000);
        assert_eq!(data.timestamp, 1_000);
        client.set_unavailable(&true);
        assert!(client.try_lastprice(&asset).is_err());
    }
}
