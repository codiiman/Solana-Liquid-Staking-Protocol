use crate::constants::*;
use crate::error::StakeError;
use crate::events::{MevDeposited, MevHarvested};
use crate::math::*;
use crate::state::Pool;
use anchor_lang::prelude::*;
use anchor_lang::system_program;

#[derive(Accounts)]
pub struct DepositMev<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,

    #[account(
        mut,
        seeds = [POOL_SEED],
        bump = pool.bump,
        has_one = mev_vault @ StakeError::InvalidVault
    )]
    pub pool: Account<'info, Pool>,

    /// CHECK: MEV vault PDA — Jito-style tip receiver for this pool.
    #[account(
        mut,
        seeds = [MEV_VAULT_SEED, pool.key().as_ref()],
        bump = pool.mev_vault_bump
    )]
    pub mev_vault: UncheckedAccount<'info>,

    pub system_program: Program<'info, System>,
}

pub fn deposit_handler(ctx: Context<DepositMev>, lamports: u64) -> Result<()> {
    require!(lamports > 0, StakeError::AmountTooSmall);

    system_program::transfer(
        CpiContext::new(
            ctx.accounts.system_program.to_account_info(),
            system_program::Transfer {
                from: ctx.accounts.payer.to_account_info(),
                to: ctx.accounts.mev_vault.to_account_info(),
            },
        ),
        lamports,
    )?;

    let pool = &mut ctx.accounts.pool;
    pool.mev_pending = checked_add(pool.mev_pending, lamports)?;

    emit!(MevDeposited {
        from: ctx.accounts.payer.key(),
        lamports,
    });
    Ok(())
}

#[derive(Accounts)]
pub struct HarvestMev<'info> {
    pub cranker: Signer<'info>,

    #[account(
        mut,
        seeds = [POOL_SEED],
        bump = pool.bump,
        has_one = mev_vault @ StakeError::InvalidVault,
        has_one = reserve @ StakeError::InvalidVault,
        has_one = treasury
    )]
    pub pool: Account<'info, Pool>,

    /// CHECK: MEV vault
    #[account(
        mut,
        seeds = [MEV_VAULT_SEED, pool.key().as_ref()],
        bump = pool.mev_vault_bump
    )]
    pub mev_vault: UncheckedAccount<'info>,

    /// CHECK: reserve
    #[account(
        mut,
        seeds = [RESERVE_SEED, pool.key().as_ref()],
        bump = pool.reserve_bump
    )]
    pub reserve: UncheckedAccount<'info>,

    /// CHECK: treasury wallet
    #[account(mut)]
    pub treasury: UncheckedAccount<'info>,

    pub system_program: Program<'info, System>,
}

pub fn harvest_handler(ctx: Context<HarvestMev>) -> Result<()> {
    let pool = &mut ctx.accounts.pool;
    require!(!pool.paused, StakeError::Paused);

    let vault_balance = ctx.accounts.mev_vault.lamports();
    let rent = Rent::get()?.minimum_balance(0);
    let harvestable = vault_balance.saturating_sub(rent);
    require!(harvestable > 0, StakeError::NothingToHarvest);

    let fee = apply_bps(harvestable, pool.mev_fee_bps)?;
    let to_pool = checked_sub(harvestable, fee)?;

    if fee > 0 {
        **ctx.accounts.mev_vault.try_borrow_mut_lamports()? = ctx
            .accounts
            .mev_vault
            .lamports()
            .checked_sub(fee)
            .ok_or(StakeError::MathOverflow)?;
        **ctx.accounts.treasury.try_borrow_mut_lamports()? = ctx
            .accounts
            .treasury
            .lamports()
            .checked_add(fee)
            .ok_or(StakeError::MathOverflow)?;
    }

    if to_pool > 0 {
        **ctx.accounts.mev_vault.try_borrow_mut_lamports()? = ctx
            .accounts
            .mev_vault
            .lamports()
            .checked_sub(to_pool)
            .ok_or(StakeError::MathOverflow)?;
        **ctx.accounts.reserve.try_borrow_mut_lamports()? = ctx
            .accounts
            .reserve
            .lamports()
            .checked_add(to_pool)
            .ok_or(StakeError::MathOverflow)?;
    }

    pool.mev_pending = 0;
    pool.total_lamports = checked_add(pool.total_lamports, to_pool)?;
    pool.reserve_lamports = checked_add(pool.reserve_lamports, to_pool)?;
    pool.last_update_slot = Clock::get()?.slot;

    emit!(MevHarvested {
        harvested: harvestable,
        treasury_fee: fee,
        to_pool,
        new_total_lamports: pool.total_lamports,
    });
    Ok(())
}
