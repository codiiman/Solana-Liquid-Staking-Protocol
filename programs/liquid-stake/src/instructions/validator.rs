use crate::constants::*;
use crate::error::StakeError;
use crate::events::{ValidatorAdded, ValidatorUpdated};
use crate::state::{Pool, ValidatorRecord};
use anchor_lang::prelude::*;

#[derive(Accounts)]
#[instruction(vote_account: Pubkey)]
pub struct AddValidator<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(
        mut,
        seeds = [POOL_SEED],
        bump = pool.bump,
        has_one = authority @ StakeError::Unauthorized
    )]
    pub pool: Account<'info, Pool>,

    #[account(
        init,
        payer = authority,
        space = 8 + ValidatorRecord::INIT_SPACE,
        seeds = [VALIDATOR_SEED, pool.key().as_ref(), vote_account.as_ref()],
        bump
    )]
    pub validator: Account<'info, ValidatorRecord>,

    /// CHECK: vote account recorded for scoring / delegation targeting.
    pub vote: UncheckedAccount<'info>,

    /// CHECK: program-owned vault that holds this validator's delegated lamports.
    /// Production deployments replace this with a native Stake account + Stake Program CPI.
    #[account(
        init,
        payer = authority,
        space = 0,
        seeds = [STAKE_VAULT_SEED, pool.key().as_ref(), vote_account.as_ref()],
        bump,
        owner = crate::ID
    )]
    pub stake_vault: UncheckedAccount<'info>,

    pub system_program: Program<'info, System>,
}

pub fn add_handler(
    ctx: Context<AddValidator>,
    vote_account: Pubkey,
    score: u32,
    mev_boost_bps: u16,
    commission_bps: u16,
) -> Result<()> {
    let pool = &mut ctx.accounts.pool;
    require!(pool.validator_count < MAX_VALIDATORS, StakeError::ValidatorListFull);
    require_keys_eq!(ctx.accounts.vote.key(), vote_account, StakeError::InvalidVault);
    require!(score <= 10_000, StakeError::InvalidFee);
    require!(mev_boost_bps <= 10_000, StakeError::InvalidFee);
    require!(commission_bps <= 10_000, StakeError::InvalidFee);

    let validator = &mut ctx.accounts.validator;
    validator.pool = pool.key();
    validator.vote_account = vote_account;
    validator.stake_account = ctx.accounts.stake_vault.key();
    validator.score = score;
    validator.mev_boost_bps = mev_boost_bps;
    validator.commission_bps = commission_bps;
    validator.target_lamports = 0;
    validator.active_lamports = 0;
    validator.last_update_epoch = Clock::get()?.epoch;
    validator.active = true;
    validator.bump = ctx.bumps.validator;
    validator.index = pool.validator_count;

    pool.validator_count = pool
        .validator_count
        .checked_add(1)
        .ok_or(StakeError::MathOverflow)?;

    emit!(ValidatorAdded {
        vote: vote_account,
        score,
    });
    Ok(())
}

#[derive(Accounts)]
pub struct UpdateValidator<'info> {
    pub authority: Signer<'info>,

    #[account(
        seeds = [POOL_SEED],
        bump = pool.bump,
        has_one = authority @ StakeError::Unauthorized
    )]
    pub pool: Account<'info, Pool>,

    #[account(
        mut,
        seeds = [VALIDATOR_SEED, pool.key().as_ref(), validator.vote_account.as_ref()],
        bump = validator.bump,
        has_one = pool
    )]
    pub validator: Account<'info, ValidatorRecord>,
}

pub fn update_handler(
    ctx: Context<UpdateValidator>,
    score: u32,
    mev_boost_bps: u16,
    commission_bps: u16,
    target_lamports: u64,
    active: bool,
) -> Result<()> {
    require!(score <= 10_000, StakeError::InvalidFee);
    require!(mev_boost_bps <= 10_000, StakeError::InvalidFee);
    require!(commission_bps <= 10_000, StakeError::InvalidFee);

    let validator = &mut ctx.accounts.validator;
    validator.score = score;
    validator.mev_boost_bps = mev_boost_bps;
    validator.commission_bps = commission_bps;
    validator.target_lamports = target_lamports;
    validator.active = active;

    emit!(ValidatorUpdated {
        vote: validator.vote_account,
        score,
        active_lamports: validator.active_lamports,
    });
    Ok(())
}
