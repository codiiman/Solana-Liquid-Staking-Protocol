use crate::constants::POOL_SEED;
use crate::error::StakeError;
use crate::events::InstantUnstaked;
use crate::math::*;
use crate::state::Pool;
use anchor_lang::prelude::*;
use anchor_spl::token::{self, Burn, Mint, Token, TokenAccount};

#[derive(Accounts)]
pub struct LiquidUnstake<'info> {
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
        mut,
        associated_token::mint = lst_mint,
        associated_token::authority = user
    )]
    pub user_lst: Account<'info, TokenAccount>,

    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<LiquidUnstake>, lst_amount: u64) -> Result<()> {
    let pool = &mut ctx.accounts.pool;
    require!(!pool.paused, StakeError::Paused);
    require!(lst_amount > 0, StakeError::AmountTooSmall);
    require!(
        ctx.accounts.user_lst.amount >= lst_amount,
        StakeError::InsufficientLst
    );

    let gross = lamports_for_lst(lst_amount, pool.total_lamports, pool.lst_supply)?;
    let fee = apply_bps(gross, pool.instant_unstake_fee_bps)?;
    let net = checked_sub(gross, fee)?;
    require!(net > 0, StakeError::AmountTooSmall);

    let available = pool.available_reserve()?;
    require!(available >= net, StakeError::InsufficientReserve);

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

    **ctx.accounts.reserve.try_borrow_mut_lamports()? = ctx
        .accounts
        .reserve
        .lamports()
        .checked_sub(net)
        .ok_or(StakeError::MathOverflow)?;
    **ctx.accounts.user.try_borrow_mut_lamports()? = ctx
        .accounts
        .user
        .lamports()
        .checked_add(net)
        .ok_or(StakeError::MathOverflow)?;

    pool.lst_supply = checked_sub(pool.lst_supply, lst_amount)?;
    pool.total_lamports = checked_sub(pool.total_lamports, gross)?;
    pool.reserve_lamports = checked_sub(pool.reserve_lamports, net)?;
    pool.protocol_fees_accrued = checked_add(pool.protocol_fees_accrued, fee)?;
    pool.last_update_slot = Clock::get()?.slot;

    emit!(InstantUnstaked {
        user: ctx.accounts.user.key(),
        lst_burned: lst_amount,
        lamports_out: net,
        fee_lamports: fee,
    });
    Ok(())
}
