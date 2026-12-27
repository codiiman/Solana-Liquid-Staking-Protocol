use crate::constants::*;
use crate::error::StakeError;
use crate::events::PoolInitialized;
use crate::state::Pool;
use anchor_lang::prelude::*;
use anchor_spl::token::{Mint, Token};

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    /// CHECK: treasury receives protocol fees; validated as a system account destination later.
    pub treasury: UncheckedAccount<'info>,

    #[account(
        init,
        payer = authority,
        space = 8 + Pool::INIT_SPACE,
        seeds = [POOL_SEED],
        bump
    )]
    pub pool: Account<'info, Pool>,

    #[account(
        init,
        payer = authority,
        seeds = [LST_MINT_SEED, pool.key().as_ref()],
        bump,
        mint::decimals = LST_DECIMALS,
        mint::authority = pool,
        mint::freeze_authority = pool
    )]
    pub lst_mint: Account<'info, Mint>,

    /// CHECK: SOL reserve PDA, created as a system account owned by the program via seeds.
    #[account(
        init,
        payer = authority,
        space = 0,
        seeds = [RESERVE_SEED, pool.key().as_ref()],
        bump,
        owner = crate::ID
    )]
    pub reserve: UncheckedAccount<'info>,

    /// CHECK: MEV tip vault PDA.
    #[account(
        init,
        payer = authority,
        space = 0,
        seeds = [MEV_VAULT_SEED, pool.key().as_ref()],
        bump,
        owner = crate::ID
    )]
    pub mev_vault: UncheckedAccount<'info>,

    /// CHECK: stake authority PDA used as withdrawer/staker for delegated stake accounts.
    #[account(
        seeds = [STAKE_AUTH_SEED, pool.key().as_ref()],
        bump
    )]
    pub stake_authority: UncheckedAccount<'info>,

    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
}

pub fn handler(ctx: Context<Initialize>, cooldown_slots: Option<u64>) -> Result<()> {
    let pool = &mut ctx.accounts.pool;
    pool.authority = ctx.accounts.authority.key();
    pool.pending_authority = Pubkey::default();
    pool.treasury = ctx.accounts.treasury.key();
    pool.lst_mint = ctx.accounts.lst_mint.key();
    pool.reserve = ctx.accounts.reserve.key();
    pool.mev_vault = ctx.accounts.mev_vault.key();
    pool.stake_authority = ctx.accounts.stake_authority.key();

    pool.total_lamports = 0;
    pool.lst_supply = 0;
    pool.reserve_lamports = 0;
    pool.delegated_lamports = 0;
    pool.pending_unstake_lamports = 0;
    pool.mev_pending = 0;
    pool.protocol_fees_accrued = 0;

    pool.validator_count = 0;
    pool.deposit_fee_bps = DEFAULT_DEPOSIT_FEE_BPS;
    pool.instant_unstake_fee_bps = DEFAULT_INSTANT_UNSTAKE_FEE_BPS;
    pool.delayed_unstake_fee_bps = DEFAULT_DELAYED_UNSTAKE_FEE_BPS;
    pool.mev_fee_bps = DEFAULT_MEV_FEE_BPS;
    pool.min_stake_lamports = DEFAULT_MIN_STAKE_LAMPORTS;
    pool.unstake_cooldown_slots = cooldown_slots.unwrap_or(DEFAULT_COOLDOWN_SLOTS);
    pool.last_update_slot = Clock::get()?.slot;
    pool.last_update_epoch = Clock::get()?.epoch;
    pool.ticket_nonce = 0;
    pool.paused = false;

    pool.bump = ctx.bumps.pool;
    pool.lst_mint_bump = ctx.bumps.lst_mint;
    pool.reserve_bump = ctx.bumps.reserve;
    pool.mev_vault_bump = ctx.bumps.mev_vault;
    pool.stake_auth_bump = ctx.bumps.stake_authority;
    pool._reserved = [0u8; 64];

    require!(
        pool.unstake_cooldown_slots > 0,
        StakeError::AmountTooSmall
    );

    emit!(PoolInitialized {
        pool: pool.key(),
        authority: pool.authority,
        lst_mint: pool.lst_mint,
    });
    Ok(())
}
