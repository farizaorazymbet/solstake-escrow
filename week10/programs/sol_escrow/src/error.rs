use anchor_lang::prelude::*;

#[error_code]
pub enum EscrowError {
    #[msg("Invalid status for this operation")]
    InvalidStatus,
    #[msg("Only buyer can do this")]
    OnlyBuyer,
    #[msg("Only seller can do this")]
    OnlySeller,
    #[msg("Only arbiter can do this")]
    OnlyArbiter,
    #[msg("Amount must be > 0")]
    ZeroAmount,
    #[msg("Insufficient funds")]
    InsufficientFunds,
    #[msg("Deadline expired")]
    DeadlineExpired,
    #[msg("Deadline not reached yet")]
    DeadlineNotReached,
    #[msg("Percentage must be 0..100")]
    InvalidPercentage,
    #[msg("Wrong deposit amount")]
    WrongDepositAmount,
    #[msg("Deadline must be in the future")]
    DeadlineInPast,
}
