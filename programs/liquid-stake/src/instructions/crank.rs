use crate::constants::*;
use crate::error::StakeError;
use crate::events::RewardsSynced;
use crate::math::*;
use crate::state::{Pool, ValidatorRecord};
use anchor_lang::prelude::*;

/// Permissionless crank: fold observed stake-account growth (inflation rewards)
/// into pool TVL so the hSOL exchange rate appreciates.
#[derive(Accounts)]
pub struct SyncValidatorRewards<'info> {
    pub cranker: Signer<'info>,

    #[account(
        mut,
        seeds = [POOL_SEED],
        bump = pool.bump
    )]
    pub pool: Account<'info, Pool>,

    #[account(
        mut,
        seeds = [VALIDATOR_SEED, pool.key().as_ref(), validator.vote_account.as_ref()],
        bump = validator.bump,
        has_one = pool
    )]
    pub validator: Account<'info, ValidatorRecord>,

    /// CHECK: validator stake vault; balance is read, not mutated here.
    #[account(
        seeds = [STAKE_VAULT_SEED, pool.key().as_ref(), validator.vote_account.as_ref()],
        bump
    )]
    pub stake_account: UncheckedAccount<'info>,
}

pub fn sync_rewards_handler(ctx: Context<SyncValidatorRewards>) -> Result<()> {
    let pool = &mut ctx.accounts.pool;
    require!(!pool.paused, StakeError::Paused);

    let validator = &mut ctx.accounts.validator;
    require!(validator.active, StakeError::ValidatorInactive);
    require_keys_eq!(
        ctx.accounts.stake_account.key(),
        validator.stake_account,
        StakeError::InvalidVault
    );

    let rent = Rent::get()?.minimum_balance(0);
    let observed = ctx.accounts.stake_account.lamports().saturating_sub(rent);
    let previous = validator.active_lamports;
    if observed > previous {
        let rewards = checked_sub(observed, previous)?;
        pool.total_lamports = checked_add(pool.total_lamports, rewards)?;
        pool.delegated_lamports = checked_add(pool.delegated_lamports, rewards)?;
        validator.active_lamports = observed;
    } else {
        validator.active_lamports = observed;
        if observed < previous {
            let drop = checked_sub(previous, observed)?;
            pool.delegated_lamports = pool.delegated_lamports.saturating_sub(drop);
            pool.total_lamports = pool.total_lamports.saturating_sub(drop);
        }
    }

    let clock = Clock::get()?;
    validator.last_update_epoch = clock.epoch;
    pool.last_update_epoch = clock.epoch;
    pool.last_update_slot = clock.slot;

    emit!(RewardsSynced {
        previous_total: previous,
        new_total: pool.total_lamports,
        epoch: clock.epoch,
    });
    Ok(())
}

/// Move liquid reserve SOL into a validator stake vault and record the delegation.
/// A production deployment would CPI into the Stake Program instead of a vault PDA.
#[derive(Accounts)]
pub struct AccountDelegation<'info> {
    pub authority: Signer<'info>,

    #[account(
        mut,
        seeds = [POOL_SEED],
        bump = pool.bump,
        has_one = authority @ StakeError::Unauthorized,
        has_one = reserve @ StakeError::InvalidVault
    )]
    pub pool: Account<'info, Pool>,

    /// CHECK: reserve
    #[account(
        mut,
        seeds = [RESERVE_SEED, pool.key().as_ref()],
        bump = pool.reserve_bump
    )]
    pub reserve: UncheckedAccount<'info>,

    #[account(
        mut,
        seeds = [VALIDATOR_SEED, pool.key().as_ref(), validator.vote_account.as_ref()],
        bump = validator.bump,
        has_one = pool
    )]
    pub validator: Account<'info, ValidatorRecord>,

    /// CHECK: validator stake vault that receives delegated lamports.
    #[account(
        mut,
        seeds = [STAKE_VAULT_SEED, pool.key().as_ref(), validator.vote_account.as_ref()],
        bump
    )]
    pub stake_account: UncheckedAccount<'info>,
}

pub fn account_delegation_handler(ctx: Context<AccountDelegation>, lamports: u64) -> Result<()> {
    let pool = &mut ctx.accounts.pool;
    require!(lamports > 0, StakeError::AmountTooSmall);
    require!(
        pool.available_reserve()? >= lamports,
        StakeError::InsufficientReserve
    );
    require_keys_eq!(
        ctx.accounts.stake_account.key(),
        ctx.accounts.validator.stake_account,
        StakeError::InvalidVault
    );

    **ctx.accounts.reserve.try_borrow_mut_lamports()? = ctx
        .accounts
        .reserve
        .lamports()
        .checked_sub(lamports)
        .ok_or(StakeError::MathOverflow)?;
    **ctx.accounts.stake_account.try_borrow_mut_lamports()? = ctx
        .accounts
        .stake_account
        .lamports()
        .checked_add(lamports)
        .ok_or(StakeError::MathOverflow)?;

    pool.reserve_lamports = checked_sub(pool.reserve_lamports, lamports)?;
    pool.delegated_lamports = checked_add(pool.delegated_lamports, lamports)?;

    let validator = &mut ctx.accounts.validator;
    validator.active_lamports = checked_add(validator.active_lamports, lamports)?;
    validator.last_update_epoch = Clock::get()?.epoch;
    Ok(())
}

/// Return deactivated stake lamports to the liquid reserve.
#[derive(Accounts)]
pub struct CreditReserve<'info> {
    pub authority: Signer<'info>,

    #[account(
        mut,
        seeds = [POOL_SEED],
        bump = pool.bump,
        has_one = authority @ StakeError::Unauthorized,
        has_one = reserve @ StakeError::InvalidVault
    )]
    pub pool: Account<'info, Pool>,

    /// CHECK: reserve
    #[account(
        mut,
        seeds = [RESERVE_SEED, pool.key().as_ref()],
        bump = pool.reserve_bump
    )]
    pub reserve: UncheckedAccount<'info>,

    /// CHECK: validator stake vault returning lamports to the reserve.
    #[account(
        mut,
        seeds = [STAKE_VAULT_SEED, pool.key().as_ref(), validator.vote_account.as_ref()],
        bump
    )]
    pub stake_account: UncheckedAccount<'info>,

    #[account(
        mut,
        seeds = [VALIDATOR_SEED, pool.key().as_ref(), validator.vote_account.as_ref()],
        bump = validator.bump,
        has_one = pool
    )]
    pub validator: Account<'info, ValidatorRecord>,
}

pub fn credit_reserve_handler(ctx: Context<CreditReserve>, lamports: u64) -> Result<()> {
    require!(lamports > 0, StakeError::AmountTooSmall);
    let pool = &mut ctx.accounts.pool;
    require!(
        pool.delegated_lamports >= lamports,
        StakeError::InsufficientReserve
    );
    require!(
        ctx.accounts.validator.active_lamports >= lamports,
        StakeError::InsufficientReserve
    );
    require_keys_eq!(
        ctx.accounts.stake_account.key(),
        ctx.accounts.validator.stake_account,
        StakeError::InvalidVault
    );
    let rent = Rent::get()?.minimum_balance(0);
    require!(
        ctx.accounts.stake_account.lamports() >= lamports.saturating_add(rent),
        StakeError::InsufficientReserve
    );

    **ctx.accounts.stake_account.try_borrow_mut_lamports()? = ctx
        .accounts
        .stake_account
        .lamports()
        .checked_sub(lamports)
        .ok_or(StakeError::MathOverflow)?;
    **ctx.accounts.reserve.try_borrow_mut_lamports()? = ctx
        .accounts
        .reserve
        .lamports()
        .checked_add(lamports)
        .ok_or(StakeError::MathOverflow)?;

    pool.delegated_lamports = checked_sub(pool.delegated_lamports, lamports)?;
    pool.reserve_lamports = checked_add(pool.reserve_lamports, lamports)?;
    ctx.accounts.validator.active_lamports =
        checked_sub(ctx.accounts.validator.active_lamports, lamports)?;
    pool.last_update_slot = Clock::get()?.slot;
    Ok(())
}
