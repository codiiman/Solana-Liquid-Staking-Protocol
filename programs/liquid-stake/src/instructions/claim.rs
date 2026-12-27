use crate::constants::*;
use crate::error::StakeError;
use crate::events::UnstakeClaimed;
use crate::math::*;
use crate::state::{Pool, UnstakeTicket};
use anchor_lang::prelude::*;

#[derive(Accounts)]
pub struct ClaimUnstake<'info> {
    #[account(mut)]
    pub user: Signer<'info>,

    #[account(
        mut,
        seeds = [POOL_SEED],
        bump = pool.bump,
        has_one = reserve @ StakeError::InvalidVault
    )]
    pub pool: Account<'info, Pool>,

    /// CHECK: reserve PDA
    #[account(
        mut,
        seeds = [RESERVE_SEED, pool.key().as_ref()],
        bump = pool.reserve_bump
    )]
    pub reserve: UncheckedAccount<'info>,

    #[account(
        mut,
        close = user,
        seeds = [
            TICKET_SEED,
            pool.key().as_ref(),
            user.key().as_ref(),
            &ticket.nonce.to_le_bytes()
        ],
        bump = ticket.bump,
        has_one = pool,
        constraint = ticket.owner == user.key() @ StakeError::InvalidTicketOwner
    )]
    pub ticket: Account<'info, UnstakeTicket>,

    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<ClaimUnstake>) -> Result<()> {
    let ticket = &mut ctx.accounts.ticket;
    require!(!ticket.claimed, StakeError::TicketClaimed);

    let clock = Clock::get()?;
    require!(
        clock.slot >= ticket.claimable_slot,
        StakeError::TicketNotReady
    );

    let due = ticket.lamports_due;
    let pool = &mut ctx.accounts.pool;
    require!(
        ctx.accounts.reserve.lamports() >= due,
        StakeError::InsufficientReserve
    );
    require!(
        pool.reserve_lamports >= due,
        StakeError::InsufficientReserve
    );

    **ctx.accounts.reserve.try_borrow_mut_lamports()? = ctx
        .accounts
        .reserve
        .lamports()
        .checked_sub(due)
        .ok_or(StakeError::MathOverflow)?;
    **ctx.accounts.user.try_borrow_mut_lamports()? = ctx
        .accounts
        .user
        .lamports()
        .checked_add(due)
        .ok_or(StakeError::MathOverflow)?;

    ticket.claimed = true;
    pool.pending_unstake_lamports = checked_sub(pool.pending_unstake_lamports, due)?;
    pool.reserve_lamports = checked_sub(pool.reserve_lamports, due)?;
    pool.last_update_slot = clock.slot;

    emit!(UnstakeClaimed {
        user: ctx.accounts.user.key(),
        ticket: ticket.key(),
        lamports_out: due,
    });
    Ok(())
}
