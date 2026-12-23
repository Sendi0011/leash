use soroban_sdk::{contractevent, Address, Symbol};

#[contractevent]
#[derive(Clone, Debug)]
pub struct PolicyInstalled {
    #[topic]
    pub smart_account: Address,
    pub context_rule_id: u32,
}

#[contractevent]
#[derive(Clone, Debug)]
pub struct PolicyUninstalled {
    #[topic]
    pub smart_account: Address,
    pub context_rule_id: u32,
}

#[contractevent]
#[derive(Clone, Debug)]
pub struct ConfigUpdated {
    #[topic]
    pub smart_account: Address,
    pub context_rule_id: u32,
    pub field: Symbol,
}

#[contractevent]
#[derive(Clone, Debug)]
pub struct PaymentEnforced {
    #[topic]
    pub smart_account: Address,
    #[topic]
    pub context_rule_id: u32,
    pub token: Address,
    pub merchant: Address,
    pub amount: i128,
    pub usd_value: i128,
    pub budget_remaining: i128,
}
