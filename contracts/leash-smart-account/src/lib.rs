#![no_std]
//! Minimal custom smart account for Leash demos.
//! Verifies one ed25519 signer and enforces a per-authorization transfer limit from `auth_contexts`.
//! The policy here is account-local; it does not call LeashPolicy::enforce (see ADR 0009).

mod errors;
mod test;

use soroban_sdk::{
    auth::{Context, CustomAccountInterface},
    contract, contractimpl, contracttype,
    crypto::Hash,
    panic_with_error, Address, BytesN, Env, Symbol, TryFromVal, Val, Vec,
};

use crate::errors::AccountError;

#[contracttype]
#[derive(Clone)]
enum DataKey {
    Signer,
    SpendLimit,
}

#[contract]
pub struct LeashSmartAccount;

#[contractimpl]
impl LeashSmartAccount {
    pub fn __constructor(e: Env, signer: BytesN<32>, spend_limit: i128) {
        if spend_limit <= 0 {
            panic_with_error!(&e, AccountError::InvalidConfig);
        }
        e.storage().instance().set(&DataKey::Signer, &signer);
        e.storage()
            .instance()
            .set(&DataKey::SpendLimit, &spend_limit);
    }

    pub fn signer(e: Env) -> Result<BytesN<32>, AccountError> {
        e.storage()
            .instance()
            .get(&DataKey::Signer)
            .ok_or(AccountError::NotInitialized)
    }

    pub fn spend_limit(e: Env) -> Result<i128, AccountError> {
        e.storage()
            .instance()
            .get(&DataKey::SpendLimit)
            .ok_or(AccountError::NotInitialized)
    }
}

#[contractimpl]
impl CustomAccountInterface for LeashSmartAccount {
    type Signature = BytesN<64>;
    type Error = AccountError;

    #[allow(non_snake_case)]
    fn __check_auth(
        e: Env,
        signature_payload: Hash<32>,
        signature: BytesN<64>,
        auth_contexts: Vec<Context>,
    ) -> Result<(), AccountError> {
        let signer: BytesN<32> = e
            .storage()
            .instance()
            .get(&DataKey::Signer)
            .ok_or(AccountError::NotInitialized)?;
        e.crypto()
            .ed25519_verify(&signer, &signature_payload.into(), &signature);

        let limit: i128 = e
            .storage()
            .instance()
            .get(&DataKey::SpendLimit)
            .ok_or(AccountError::NotInitialized)?;
        let self_addr = e.current_contract_address();
        let transfer_fn = Symbol::new(&e, "transfer");
        let mut spent: i128 = 0;

        for context in auth_contexts.iter() {
            let c = match context {
                Context::Contract(c) => c,
                Context::CreateContractHostFn(_) | Context::CreateContractWithCtorHostFn(_) => {
                    return Err(AccountError::UnsupportedContext);
                }
            };
            if c.fn_name != transfer_fn || c.args.len() != 3 {
                return Err(AccountError::UnsupportedContext);
            }
            let from = Address::try_from_val(&e, &arg(&c.args, 0)?)
                .map_err(|_| AccountError::UnsupportedContext)?;
            if from != self_addr {
                return Err(AccountError::UnsupportedContext);
            }
            let amount = i128::try_from_val(&e, &arg(&c.args, 2)?)
                .map_err(|_| AccountError::UnsupportedContext)?;
            if amount < 0 {
                return Err(AccountError::NegativeAmount);
            }
            spent = spent.checked_add(amount).ok_or(AccountError::Overflow)?;
        }

        if spent > limit {
            return Err(AccountError::SpendLimitExceeded);
        }
        Ok(())
    }
}

fn arg(args: &Vec<Val>, index: u32) -> Result<Val, AccountError> {
    args.get(index).ok_or(AccountError::UnsupportedContext)
}
