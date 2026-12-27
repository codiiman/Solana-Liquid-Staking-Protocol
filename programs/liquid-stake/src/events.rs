use anchor_lang::prelude::*;

#[event]
pub struct PoolInitialized {
    pub pool: Pubkey,
    pub authority: Pubkey,
    pub lst_mint: Pubkey,
}

#[event]
pub struct Deposited {
    pub user: Pubkey,
    pub lamports_in: u64,
    pub lst_minted: u64,
    pub fee_lamports: u64,
    pub exchange_rate_num: u64,
    pub exchange_rate_den: u64,
}

#[event]
pub struct InstantUnstaked {
    pub user: Pubkey,
    pub lst_burned: u64,
    pub lamports_out: u64,
    pub fee_lamports: u64,
}

#[event]
pub struct UnstakeOrdered {
    pub user: Pubkey,
    pub ticket: Pubkey,
    pub lst_burned: u64,
    pub lamports_due: u64,
    pub claimable_slot: u64,
}

#[event]
pub struct UnstakeClaimed {
    pub user: Pubkey,
    pub ticket: Pubkey,
    pub lamports_out: u64,
}

#[event]
pub struct MevDeposited {
    pub from: Pubkey,
    pub lamports: u64,
}

#[event]
pub struct MevHarvested {
    pub harvested: u64,
    pub treasury_fee: u64,
    pub to_pool: u64,
    pub new_total_lamports: u64,
}

#[event]
pub struct RewardsSynced {
    pub previous_total: u64,
    pub new_total: u64,
    pub epoch: u64,
}

#[event]
pub struct ValidatorAdded {
    pub vote: Pubkey,
    pub score: u32,
}

#[event]
pub struct ValidatorUpdated {
    pub vote: Pubkey,
    pub score: u32,
    pub active_lamports: u64,
}

#[event]
pub struct FeesUpdated {
    pub deposit_fee_bps: u16,
    pub instant_unstake_fee_bps: u16,
    pub delayed_unstake_fee_bps: u16,
    pub mev_fee_bps: u16,
}

#[event]
pub struct PauseToggled {
    pub paused: bool,
}
