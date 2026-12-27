use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct UnstakeTicket {
    pub pool: Pubkey,
    pub owner: Pubkey,
    pub lst_burned: u64,
    pub lamports_due: u64,
    pub fee_lamports: u64,
    pub created_slot: u64,
    pub claimable_slot: u64,
    pub nonce: u64,
    pub claimed: bool,
    pub bump: u8,
}
