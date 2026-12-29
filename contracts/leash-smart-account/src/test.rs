#![cfg(test)]
use super::*;
use ed25519_dalek::{Signer, SigningKey};
use soroban_sdk::{
    auth::{Context, ContractContext},
    testutils::Address as _,
    vec, Address, IntoVal,
};

fn setup(e: &Env, limit: i128) -> (LeashSmartAccountClient<'_>, SigningKey) {
    let key = SigningKey::from_bytes(&[7u8; 32]);
    let pk = BytesN::from_array(e, &key.verifying_key().to_bytes());
    let id = e.register(
        LeashSmartAccount,
        LeashSmartAccountArgs::__constructor(&pk, &limit),
    );
    (LeashSmartAccountClient::new(e, &id), key)
}

fn check(
    e: &Env,
    account: &Address,
    key: &SigningKey,
    amount: i128,
) -> Result<(), Result<AccountError, soroban_sdk::InvokeError>> {
    let payload_bytes = [9u8; 32];
    let payload = BytesN::from_array(e, &payload_bytes);
    let sig = BytesN::from_array(e, &key.sign(&payload_bytes).to_bytes()).into_val(e);
    let ctx = Context::Contract(ContractContext {
        contract: Address::generate(e),
        fn_name: Symbol::new(e, "transfer"),
        args: vec![
            e,
            account.clone().into_val(e),
            Address::generate(e).into_val(e),
            amount.into_val(e),
        ],
    });
    e.try_invoke_contract_check_auth::<AccountError>(account, &payload, sig, &vec![e, ctx])
}

#[test]
fn constructor_sets_signer_and_limit() {
    let e = Env::default();
    let (client, key) = setup(&e, 1000);
    assert_eq!(
        client.signer(),
        BytesN::from_array(&e, &key.verifying_key().to_bytes())
    );
    assert_eq!(client.spend_limit(), 1000);
}

#[test]
#[should_panic(expected = "Error(Contract, #2)")]
fn constructor_rejects_zero_limit() {
    let e = Env::default();
    let key = SigningKey::from_bytes(&[7u8; 32]);
    let pk = BytesN::from_array(&e, &key.verifying_key().to_bytes());
    e.register(
        LeashSmartAccount,
        LeashSmartAccountArgs::__constructor(&pk, &0_i128),
    );
}

#[test]
#[should_panic(expected = "Error(Contract, #2)")]
fn constructor_rejects_negative_limit() {
    let e = Env::default();
    let key = SigningKey::from_bytes(&[7u8; 32]);
    let pk = BytesN::from_array(&e, &key.verifying_key().to_bytes());
    e.register(
        LeashSmartAccount,
        LeashSmartAccountArgs::__constructor(&pk, &-1_i128),
    );
}

#[test]
fn allows_signed_transfer_within_limit_and_denies_excess() {
    let e = Env::default();
    let (client, key) = setup(&e, 1000);
    assert_eq!(check(&e, &client.address, &key, 600), Ok(()));
    assert_eq!(
        check(&e, &client.address, &key, 1001),
        Err(Ok(AccountError::SpendLimitExceeded))
    );
}

#[test]
fn rejects_wrong_signer() {
    let e = Env::default();
    let (client, _) = setup(&e, 1000);
    let attacker = SigningKey::from_bytes(&[8u8; 32]);
    assert!(check(&e, &client.address, &attacker, 100).is_err());
}

#[test]
fn rejects_transfer_from_another_account() {
    let e = Env::default();
    let (client, key) = setup(&e, 1000);
    let payload_bytes = [9u8; 32];
    let payload = BytesN::from_array(&e, &payload_bytes);
    let sig = BytesN::from_array(&e, &key.sign(&payload_bytes).to_bytes()).into_val(&e);
    let ctx = Context::Contract(ContractContext {
        contract: Address::generate(&e),
        fn_name: Symbol::new(&e, "transfer"),
        args: vec![
            &e,
            Address::generate(&e).into_val(&e),
            Address::generate(&e).into_val(&e),
            100_i128.into_val(&e),
        ],
    });
    assert_eq!(
        e.try_invoke_contract_check_auth::<AccountError>(
            &client.address,
            &payload,
            sig,
            &vec![&e, ctx],
        ),
        Err(Ok(AccountError::UnsupportedContext))
    );
}
