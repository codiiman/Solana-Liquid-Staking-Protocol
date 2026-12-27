use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct Pool {
    pub authority: Pubkey,
    pub pending_authority: Pubkey,
    pub treasury: Pubkey,
    pub lst_mint: Pubkey,
    pub reserve: Pubkey,
    pub mev_vault: Pubkey,
    pub stake_authority: Pubkey,

    /// SOL controlled by the pool: reserve + delegated stake + pending claims backing.
    pub total_lamports: u64,
    pub lst_supply: u64,
    pub reserve_lamports: u64,
    pub delegated_lamports: u64,
    pub pending_unstake_lamports: u64,
    pub mev_pending: u64,
    pub protocol_fees_accrued: u64,

    pub validator_count: u32,
    pub deposit_fee_bps: u16,
    pub instant_unstake_fee_bps: u16,
    pub delayed_unstake_fee_bps: u16,
    pub mev_fee_bps: u16,
    pub min_stake_lamports: u64,
    pub unstake_cooldown_slots: u64,
    pub last_update_slot: u64,
    pub last_update_epoch: u64,
    pub ticket_nonce: u64,

    pub paused: bool,
    pub bump: u8,
    pub lst_mint_bump: u8,
    pub reserve_bump: u8,
    pub mev_vault_bump: u8,
    pub stake_auth_bump: u8,
    pub _reserved: [u8; 64],
}

impl Pool {
    /// Liquid SOL that can leave the reserve for instant unstake or delegation.
    /// Pending delayed-unstake claims and accrued protocol fees stay reserved.
    pub fn available_reserve(&self) -> Result<u64> {
        self.reserve_lamports
            .checked_sub(self.pending_unstake_lamports)
            .and_then(|v| v.checked_sub(self.protocol_fees_accrued))
            .ok_or(crate::error::StakeError::InsufficientReserve.into())
    }
}
