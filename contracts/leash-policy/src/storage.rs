use soroban_sdk::{contracttype, panic_with_error, Address, Env};

use crate::errors::LeashError;
use crate::types::{InstallParams, PolicyRecord, PolicyState};

pub const DAY_LEDGERS: u32 = 17_280;
pub const POLICY_EXTEND_TO: u32 = 30 * DAY_LEDGERS;
pub const POLICY_TTL_THRESHOLD: u32 = POLICY_EXTEND_TO - DAY_LEDGERS;

#[contracttype]
#[derive(Clone)]
pub enum DataKey {
    Policy(Address, u32),
}

pub fn policy_key(smart_account: &Address, context_rule_id: &u32) -> DataKey {
    DataKey::Policy(smart_account.clone(), *context_rule_id)
}

pub fn bump_instance_ttl(e: &Env) {
    e.storage()
        .instance()
        .extend_ttl(POLICY_TTL_THRESHOLD, POLICY_EXTEND_TO);
}

pub fn bump_policy_ttl(e: &Env, key: &DataKey) {
    e.storage()
        .persistent()
        .extend_ttl(key, POLICY_TTL_THRESHOLD, POLICY_EXTEND_TO);
}

pub fn get_config(e: &Env, smart_account: &Address, context_rule_id: &u32) -> InstallParams {
    get_record(e, smart_account, context_rule_id).params
}

pub fn get_state(e: &Env, smart_account: &Address, context_rule_id: &u32) -> PolicyState {
    get_record(e, smart_account, context_rule_id).state
}

pub fn get_record(e: &Env, smart_account: &Address, context_rule_id: &u32) -> PolicyRecord {
    let key = policy_key(smart_account, context_rule_id);
    let Some(v) = e.storage().persistent().get::<_, PolicyRecord>(&key) else {
        panic_with_error!(e, LeashError::NotInstalled);
    };
    bump_policy_ttl(e, &key);
    v
}

pub fn set_record(e: &Env, smart_account: &Address, context_rule_id: &u32, rec: &PolicyRecord) {
    let key = policy_key(smart_account, context_rule_id);
    e.storage().persistent().set(&key, rec);
    bump_policy_ttl(e, &key);
}

pub fn remove_state(e: &Env, smart_account: &Address, context_rule_id: &u32) {
    let key = policy_key(smart_account, context_rule_id);
    e.storage().persistent().remove(&key);
}
