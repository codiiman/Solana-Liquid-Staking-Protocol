use anchor_lang::prelude::*;

pub const POOL_SEED: &[u8] = b"pool";
pub const LST_MINT_SEED: &[u8] = b"lst_mint";
pub const RESERVE_SEED: &[u8] = b"reserve";
pub const MEV_VAULT_SEED: &[u8] = b"mev_vault";
pub const VALIDATOR_SEED: &[u8] = b"validator";
pub const TICKET_SEED: &[u8] = b"ticket";
pub const STAKE_AUTH_SEED: &[u8] = b"stake_auth";
pub const STAKE_VAULT_SEED: &[u8] = b"stake_vault";

pub const LST_DECIMALS: u8 = 9;
pub const BPS_DENOMINATOR: u64 = 10_000;
pub const MAX_VALIDATORS: u32 = 256;
pub const MAX_FEE_BPS: u16 = 1_000; // 10% hard cap
pub const DEFAULT_DEPOSIT_FEE_BPS: u16 = 0;
pub const DEFAULT_INSTANT_UNSTAKE_FEE_BPS: u16 = 30; // 0.30%
pub const DEFAULT_DELAYED_UNSTAKE_FEE_BPS: u16 = 10; // 0.10%
pub const DEFAULT_MEV_FEE_BPS: u16 = 500; // 5% of MEV to treasury
pub const DEFAULT_MIN_STAKE_LAMPORTS: u64 = 10_000_000; // 0.01 SOL
pub const DEFAULT_COOLDOWN_SLOTS: u64 = 432_000; // ~2 epochs on mainnet-ish
pub const MIN_RESERVE_LAMPORTS: u64 = 1_000_000; // keep rent-safe dust
