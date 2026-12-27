use crate::constants::*;
use crate::error::StakeError;
use crate::events::Deposited;
use crate::math::*;
use crate::state::Pool;
use anchor_lang::prelude::*;
use anchor_lang::system_program;
use anchor_spl::associated_token::AssociatedToken;
use anchor_spl::token::{self, Mint, MintTo, Token, TokenAccount};

#[derive(Accounts)]
pub struct Deposit<'info> {
    #[account(mut)]
    pub user: Signer<'info>,

    #[account(
        mut,
        seeds = [POOL_SEED],
        bump = pool.bump,
        has_one = lst_mint @ StakeError::InvalidMint,
        has_one = reserve @ StakeError::InvalidVault
    )]
    pub pool: Account<'info, Pool>,

    #[account(mut)]
    pub lst_mint: Account<'info, Mint>,

    /// CHECK: reserve PDA
    #[account(
        mut,
        seeds = [RESERVE_SEED, pool.key().as_ref()],
        bump = pool.reserve_bump
    )]
    pub reserve: UncheckedAccount<'info>,

    #[account(
        init_if_needed,
        payer = user,
        associated_token::mint = lst_mint,
        associated_token::authority = user
    )]
    pub user_lst: Account<'info, TokenAccount>,

    pub token_program: Program<'info, Token>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<Deposit>, lamports: u64) -> Result<()> {
    let pool = &mut ctx.accounts.pool;
    require!(!pool.paused, StakeError::Paused);
    require!(lamports >= pool.min_stake_lamports, StakeError::AmountTooSmall);

    let fee = apply_bps(lamports, pool.deposit_fee_bps)?;
    let credited = checked_sub(lamports, fee)?;
    let lst_out = lst_for_deposit(credited, pool.total_lamports, pool.lst_supply)?;
    require!(lst_out > 0, StakeError::AmountTooSmall);

    system_program::transfer(
        CpiContext::new(
            ctx.accounts.system_program.to_account_info(),
            system_program::Transfer {
                from: ctx.accounts.user.to_account_info(),
                to: ctx.accounts.reserve.to_account_info(),
            },
        ),
        lamports,
    )?;

    let seeds: &[&[u8]] = &[POOL_SEED, &[pool.bump]];
    token::mint_to(
        CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            MintTo {
                mint: ctx.accounts.lst_mint.to_account_info(),
                to: ctx.accounts.user_lst.to_account_info(),
                authority: pool.to_account_info(),
            },
            &[seeds],
        ),
        lst_out,
    )?;

    pool.total_lamports = checked_add(pool.total_lamports, credited)?;
    pool.lst_supply = checked_add(pool.lst_supply, lst_out)?;
    pool.reserve_lamports = checked_add(pool.reserve_lamports, lamports)?;
    pool.protocol_fees_accrued = checked_add(pool.protocol_fees_accrued, fee)?;
    pool.last_update_slot = Clock::get()?.slot;

    let (num, den) = exchange_rate(pool.total_lamports, pool.lst_supply);
    emit!(Deposited {
        user: ctx.accounts.user.key(),
        lamports_in: lamports,
        lst_minted: lst_out,
        fee_lamports: fee,
        exchange_rate_num: num,
        exchange_rate_den: den,
    });
    Ok(())
}
