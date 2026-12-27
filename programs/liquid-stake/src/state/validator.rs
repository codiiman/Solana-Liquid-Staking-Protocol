use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct ValidatorRecord {
    pub pool: Pubkey,
    pub vote_account: Pubkey,
    pub stake_account: Pubkey,
    /// Composite score: uptime/commission/MEV performance, 0..=10_000.
    pub score: u32,
    pub mev_boost_bps: u16,
    pub commission_bps: u16,
    pub target_lamports: u64,
    pub active_lamports: u64,
    pub last_update_epoch: u64,
    pub active: bool,
    pub bump: u8,
    pub index: u32,
}
