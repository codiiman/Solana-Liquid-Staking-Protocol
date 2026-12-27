use crate::constants::*;
use crate::error::StakeError;
use crate::events::UnstakeOrdered;
use crate::math::*;
use crate::state::{Pool, UnstakeTicket};
use anchor_lang::prelude::*;
use anchor_spl::token::{self, Burn, Mint, Token, TokenAccount};

#[derive(Accounts)]
pub struct OrderUnstake<'info> {
    #[account(mut)]
    pub user: Signer<'info>,

    #[account(
        mut,
        seeds = [POOL_SEED],
        bump = pool.bump,
        has_one = lst_mint @ StakeError::InvalidMint
    )]
    pub pool: Account<'info, Pool>,

    #[account(mut)]
    pub lst_mint: Account<'info, Mint>,

    #[account(
        mut,
        associated_token::mint = lst_mint,
        associated_token::authority = user
    )]
    pub user_lst: Account<'info, TokenAccount>,

    #[account(
        init,
        payer = user,
        space = 8 + UnstakeTicket::INIT_SPACE,
        seeds = [TICKET_SEED, pool.key().as_ref(), user.key().as_ref(), &pool.ticket_nonce.to_le_bytes()],
        bump
    )]
    pub ticket: Account<'info, UnstakeTicket>,

    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<OrderUnstake>, lst_amount: u64) -> Result<()> {
    let pool = &mut ctx.accounts.pool;
    require!(!pool.paused, StakeError::Paused);
    require!(lst_amount > 0, StakeError::AmountTooSmall);
    require!(
        ctx.accounts.user_lst.amount >= lst_amount,
        StakeError::InsufficientLst
    );

    let gross = lamports_for_lst(lst_amount, pool.total_lamports, pool.lst_supply)?;
    let fee = apply_bps(gross, pool.delayed_unstake_fee_bps)?;
    let net = checked_sub(gross, fee)?;
    require!(net > 0, StakeError::AmountTooSmall);

    token::burn(
        CpiContext::new(
            ctx.accounts.token_program.to_account_info(),
            Burn {
                mint: ctx.accounts.lst_mint.to_account_info(),
                from: ctx.accounts.user_lst.to_account_info(),
                authority: ctx.accounts.user.to_account_info(),
            },
        ),
        lst_amount,
    )?;

    let clock = Clock::get()?;
    let ticket = &mut ctx.accounts.ticket;
    ticket.pool = pool.key();
    ticket.owner = ctx.accounts.user.key();
    ticket.lst_burned = lst_amount;
    ticket.lamports_due = net;
    ticket.fee_lamports = fee;
    ticket.created_slot = clock.slot;
    ticket.claimable_slot = clock
        .slot
        .checked_add(pool.unstake_cooldown_slots)
        .ok_or(StakeError::MathOverflow)?;
    ticket.nonce = pool.ticket_nonce;
    ticket.claimed = false;
    ticket.bump = ctx.bumps.ticket;

    pool.ticket_nonce = checked_add(pool.ticket_nonce, 1)?;
    pool.lst_supply = checked_sub(pool.lst_supply, lst_amount)?;
    pool.total_lamports = checked_sub(pool.total_lamports, gross)?;
    pool.pending_unstake_lamports = checked_add(pool.pending_unstake_lamports, net)?;
    pool.protocol_fees_accrued = checked_add(pool.protocol_fees_accrued, fee)?;
    pool.last_update_slot = clock.slot;

    emit!(UnstakeOrdered {
        user: ctx.accounts.user.key(),
        ticket: ticket.key(),
        lst_burned: lst_amount,
        lamports_due: net,
        claimable_slot: ticket.claimable_slot,
    });
    Ok(())
}
