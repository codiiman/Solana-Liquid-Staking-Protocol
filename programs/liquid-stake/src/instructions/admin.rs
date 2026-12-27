use crate::constants::*;
use crate::error::StakeError;
use crate::events::{FeesUpdated, PauseToggled};
use crate::math::*;
use crate::state::Pool;
use anchor_lang::prelude::*;

#[derive(Accounts)]
pub struct AdminPool<'info> {
    pub authority: Signer<'info>,

    #[account(
        mut,
        seeds = [POOL_SEED],
        bump = pool.bump,
        has_one = authority @ StakeError::Unauthorized
    )]
    pub pool: Account<'info, Pool>,
}

pub fn set_fees_handler(
    ctx: Context<AdminPool>,
    deposit_fee_bps: u16,
    instant_unstake_fee_bps: u16,
    delayed_unstake_fee_bps: u16,
    mev_fee_bps: u16,
) -> Result<()> {
    require!(deposit_fee_bps <= MAX_FEE_BPS, StakeError::InvalidFee);
    require!(instant_unstake_fee_bps <= MAX_FEE_BPS, StakeError::InvalidFee);
    require!(delayed_unstake_fee_bps <= MAX_FEE_BPS, StakeError::InvalidFee);
    require!(mev_fee_bps <= MAX_FEE_BPS, StakeError::InvalidFee);

    let pool = &mut ctx.accounts.pool;
    pool.deposit_fee_bps = deposit_fee_bps;
    pool.instant_unstake_fee_bps = instant_unstake_fee_bps;
    pool.delayed_unstake_fee_bps = delayed_unstake_fee_bps;
    pool.mev_fee_bps = mev_fee_bps;

    emit!(FeesUpdated {
        deposit_fee_bps,
        instant_unstake_fee_bps,
        delayed_unstake_fee_bps,
        mev_fee_bps,
    });
    Ok(())
}

pub fn set_paused_handler(ctx: Context<AdminPool>, paused: bool) -> Result<()> {
    ctx.accounts.pool.paused = paused;
    emit!(PauseToggled { paused });
    Ok(())
}

pub fn propose_authority_handler(ctx: Context<AdminPool>, new_authority: Pubkey) -> Result<()> {
    ctx.accounts.pool.pending_authority = new_authority;
    Ok(())
}

#[derive(Accounts)]
pub struct AcceptAuthority<'info> {
    pub new_authority: Signer<'info>,

    #[account(
        mut,
        seeds = [POOL_SEED],
        bump = pool.bump
    )]
    pub pool: Account<'info, Pool>,
}

pub fn accept_authority_handler(ctx: Context<AcceptAuthority>) -> Result<()> {
    let pool = &mut ctx.accounts.pool;
    require_keys_eq!(
        pool.pending_authority,
        ctx.accounts.new_authority.key(),
        StakeError::Unauthorized
    );
    pool.authority = pool.pending_authority;
    pool.pending_authority = Pubkey::default();
    Ok(())
}

#[derive(Accounts)]
pub struct WithdrawFees<'info> {
    pub authority: Signer<'info>,

    #[account(
        mut,
        seeds = [POOL_SEED],
        bump = pool.bump,
        has_one = authority @ StakeError::Unauthorized,
        has_one = reserve @ StakeError::InvalidVault,
        has_one = treasury
    )]
    pub pool: Account<'info, Pool>,

    /// CHECK: reserve
    #[account(
        mut,
        seeds = [RESERVE_SEED, pool.key().as_ref()],
        bump = pool.reserve_bump
    )]
    pub reserve: UncheckedAccount<'info>,

    /// CHECK: treasury
    #[account(mut)]
    pub treasury: UncheckedAccount<'info>,
}

pub fn withdraw_fees_handler(ctx: Context<WithdrawFees>, lamports: u64) -> Result<()> {
    let pool = &mut ctx.accounts.pool;
    require!(lamports > 0, StakeError::AmountTooSmall);
    require!(
        pool.protocol_fees_accrued >= lamports,
        StakeError::InsufficientReserve
    );
    require!(
        pool.available_reserve()? >= lamports,
        StakeError::InsufficientReserve
    );

    **ctx.accounts.reserve.try_borrow_mut_lamports()? = ctx
        .accounts
        .reserve
        .lamports()
        .checked_sub(lamports)
        .ok_or(StakeError::MathOverflow)?;
    **ctx.accounts.treasury.try_borrow_mut_lamports()? = ctx
        .accounts
        .treasury
        .lamports()
        .checked_add(lamports)
        .ok_or(StakeError::MathOverflow)?;

    pool.protocol_fees_accrued = checked_sub(pool.protocol_fees_accrued, lamports)?;
    pool.reserve_lamports = checked_sub(pool.reserve_lamports, lamports)?;
    Ok(())
}

pub fn set_params_handler(
    ctx: Context<AdminPool>,
    min_stake_lamports: u64,
    unstake_cooldown_slots: u64,
) -> Result<()> {
    require!(min_stake_lamports > 0, StakeError::AmountTooSmall);
    require!(unstake_cooldown_slots > 0, StakeError::AmountTooSmall);
    let pool = &mut ctx.accounts.pool;
    pool.min_stake_lamports = min_stake_lamports;
    pool.unstake_cooldown_slots = unstake_cooldown_slots;
    Ok(())
}
