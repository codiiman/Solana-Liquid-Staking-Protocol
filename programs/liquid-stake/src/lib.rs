use anchor_lang::prelude::*;

pub mod constants;
pub mod error;
pub mod events;
pub mod instructions;
pub mod math;
pub mod state;

use instructions::*;

declare_id!("Fg6PaFpoGXkYsidMpWTK6W2BeZ7FEfcYkg476zPFsLnS");

#[program]
pub mod liquid_stake {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>, cooldown_slots: Option<u64>) -> Result<()> {
        initialize::handler(ctx, cooldown_slots)
    }

    pub fn deposit(ctx: Context<Deposit>, lamports: u64) -> Result<()> {
        deposit::handler(ctx, lamports)
    }

    pub fn liquid_unstake(ctx: Context<LiquidUnstake>, lst_amount: u64) -> Result<()> {
        liquid_unstake::handler(ctx, lst_amount)
    }

    pub fn order_unstake(ctx: Context<OrderUnstake>, lst_amount: u64) -> Result<()> {
        order_unstake::handler(ctx, lst_amount)
    }

    pub fn claim_unstake(ctx: Context<ClaimUnstake>) -> Result<()> {
        claim::handler(ctx)
    }

    pub fn deposit_mev(ctx: Context<DepositMev>, lamports: u64) -> Result<()> {
        mev::deposit_handler(ctx, lamports)
    }

    pub fn harvest_mev(ctx: Context<HarvestMev>) -> Result<()> {
        mev::harvest_handler(ctx)
    }

    pub fn sync_validator_rewards(ctx: Context<SyncValidatorRewards>) -> Result<()> {
        crank::sync_rewards_handler(ctx)
    }

    pub fn account_delegation(ctx: Context<AccountDelegation>, lamports: u64) -> Result<()> {
        crank::account_delegation_handler(ctx, lamports)
    }

    pub fn credit_reserve(ctx: Context<CreditReserve>, lamports: u64) -> Result<()> {
        crank::credit_reserve_handler(ctx, lamports)
    }

    pub fn add_validator(
        ctx: Context<AddValidator>,
        vote_account: Pubkey,
        score: u32,
        mev_boost_bps: u16,
        commission_bps: u16,
    ) -> Result<()> {
        validator::add_handler(ctx, vote_account, score, mev_boost_bps, commission_bps)
    }

    pub fn update_validator(
        ctx: Context<UpdateValidator>,
        score: u32,
        mev_boost_bps: u16,
        commission_bps: u16,
        target_lamports: u64,
        active: bool,
    ) -> Result<()> {
        validator::update_handler(
            ctx,
            score,
            mev_boost_bps,
            commission_bps,
            target_lamports,
            active,
        )
    }

    pub fn set_fees(
        ctx: Context<AdminPool>,
        deposit_fee_bps: u16,
        instant_unstake_fee_bps: u16,
        delayed_unstake_fee_bps: u16,
        mev_fee_bps: u16,
    ) -> Result<()> {
        admin::set_fees_handler(
            ctx,
            deposit_fee_bps,
            instant_unstake_fee_bps,
            delayed_unstake_fee_bps,
            mev_fee_bps,
        )
    }

    pub fn set_paused(ctx: Context<AdminPool>, paused: bool) -> Result<()> {
        admin::set_paused_handler(ctx, paused)
    }

    pub fn propose_authority(ctx: Context<AdminPool>, new_authority: Pubkey) -> Result<()> {
        admin::propose_authority_handler(ctx, new_authority)
    }

    pub fn accept_authority(ctx: Context<AcceptAuthority>) -> Result<()> {
        admin::accept_authority_handler(ctx)
    }

    pub fn withdraw_fees(ctx: Context<WithdrawFees>, lamports: u64) -> Result<()> {
        admin::withdraw_fees_handler(ctx, lamports)
    }

    pub fn set_params(
        ctx: Context<AdminPool>,
        min_stake_lamports: u64,
        unstake_cooldown_slots: u64,
    ) -> Result<()> {
        admin::set_params_handler(ctx, min_stake_lamports, unstake_cooldown_slots)
    }
}
