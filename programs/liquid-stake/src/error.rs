use anchor_lang::prelude::*;

#[error_code]
pub enum StakeError {
    #[msg("Pool is paused")]
    Paused,
    #[msg("Unauthorized")]
    Unauthorized,
    #[msg("Amount is below the minimum")]
    AmountTooSmall,
    #[msg("Insufficient reserve liquidity")]
    InsufficientReserve,
    #[msg("Insufficient LST balance")]
    InsufficientLst,
    #[msg("Math overflow")]
    MathOverflow,
    #[msg("Division by zero")]
    DivisionByZero,
    #[msg("Invalid fee configuration")]
    InvalidFee,
    #[msg("Validator list is full")]
    ValidatorListFull,
    #[msg("Validator already registered")]
    ValidatorExists,
    #[msg("Validator not found or inactive")]
    ValidatorInactive,
    #[msg("Ticket is not ready to claim")]
    TicketNotReady,
    #[msg("Ticket already claimed")]
    TicketClaimed,
    #[msg("Invalid mint")]
    InvalidMint,
    #[msg("Invalid vault or reserve account")]
    InvalidVault,
    #[msg("Exchange rate would decrease beyond tolerance")]
    ExchangeRateDrop,
    #[msg("Nothing to harvest")]
    NothingToHarvest,
    #[msg("Cooldown has not elapsed")]
    CooldownActive,
    #[msg("Zero supply edge case rejected")]
    ZeroSupply,
    #[msg("Invalid ticket owner")]
    InvalidTicketOwner,
}
