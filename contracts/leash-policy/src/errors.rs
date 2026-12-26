use soroban_sdk::contracterror;

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum LeashError {
    NotInstalled = 1,
    AlreadyInstalled = 2,
    Paused = 3,
    UnsupportedContext = 4,
    AssetNotAllowed = 5,
    MerchantNotAllowed = 6,
    VelocityExceeded = 7,
    ExceedsPerTxCap = 8,
    PriceJump = 9,
    BudgetExceeded = 10,
    OracleStale = 11,
    OracleDivergent = 12,
    OracleUnavailable = 13,
    InvalidConfig = 14,
    Overflow = 15,
    UnauthorizedSigner = 16,
}
