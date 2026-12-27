use soroban_sdk::contracterror;

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum AccountError {
    NotInitialized = 1,
    InvalidConfig = 2,
    UnsupportedContext = 3,
    NegativeAmount = 4,
    SpendLimitExceeded = 5,
    Overflow = 6,
}
