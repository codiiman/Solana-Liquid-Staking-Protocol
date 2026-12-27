use crate::constants::BPS_DENOMINATOR;
use crate::error::StakeError;
use anchor_lang::prelude::*;

pub fn mul_div(a: u64, b: u64, den: u64) -> Result<u64> {
    require!(den > 0, StakeError::DivisionByZero);
    let prod = (a as u128)
        .checked_mul(b as u128)
        .ok_or(StakeError::MathOverflow)?;
    let out = prod
        .checked_div(den as u128)
        .ok_or(StakeError::DivisionByZero)?;
    u64::try_from(out).map_err(|_| StakeError::MathOverflow.into())
}

pub fn apply_bps(amount: u64, bps: u16) -> Result<u64> {
    mul_div(amount, bps as u64, BPS_DENOMINATOR)
}

pub fn checked_add(a: u64, b: u64) -> Result<u64> {
    a.checked_add(b).ok_or(StakeError::MathOverflow.into())
}

pub fn checked_sub(a: u64, b: u64) -> Result<u64> {
    a.checked_sub(b).ok_or(StakeError::MathOverflow.into())
}

/// LST minted for a deposit after fee. First depositor mints 1:1.
pub fn lst_for_deposit(lamports_after_fee: u64, total_lamports: u64, lst_supply: u64) -> Result<u64> {
    if lst_supply == 0 || total_lamports == 0 {
        return Ok(lamports_after_fee);
    }
    mul_div(lamports_after_fee, lst_supply, total_lamports)
}

/// Lamports owed for burning LST, before fee.
pub fn lamports_for_lst(lst_amount: u64, total_lamports: u64, lst_supply: u64) -> Result<u64> {
    require!(lst_supply > 0, StakeError::ZeroSupply);
    mul_div(lst_amount, total_lamports, lst_supply)
}

pub fn exchange_rate(total_lamports: u64, lst_supply: u64) -> (u64, u64) {
    if lst_supply == 0 {
        (1, 1)
    } else {
        (total_lamports, lst_supply)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_deposit_is_one_to_one() {
        assert_eq!(lst_for_deposit(1_000_000_000, 0, 0).unwrap(), 1_000_000_000);
    }

    #[test]
    fn later_deposit_uses_exchange_rate() {
        // 2 SOL backing 1 hSOL => deposit 1 SOL mints 0.5 hSOL
        let minted = lst_for_deposit(1_000_000_000, 2_000_000_000, 1_000_000_000).unwrap();
        assert_eq!(minted, 500_000_000);
    }

    #[test]
    fn unstake_round_trip_before_rewards() {
        let lamports = lamports_for_lst(500_000_000, 2_000_000_000, 1_000_000_000).unwrap();
        assert_eq!(lamports, 1_000_000_000);
    }

    #[test]
    fn fee_bps() {
        assert_eq!(apply_bps(1_000_000, 30).unwrap(), 3_000);
    }
}
