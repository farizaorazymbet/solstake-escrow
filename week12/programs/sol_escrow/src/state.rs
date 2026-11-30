use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct EscrowAccount {
    pub buyer: Pubkey,
    pub seller: Pubkey,
    pub arbiter: Pubkey,
    pub token_mint: Pubkey,
    pub escrow_id: u64,
    pub amount: u64,
    pub funded_amount: u64,
    pub status: EscrowStatus,
    pub created_at: i64,
    pub deadline: i64,
    pub platform_fee_bps: u16,
    pub bump: u8,
    pub vault_bump: u8,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, Eq, InitSpace)]
pub enum EscrowStatus {
    Created,
    Funded,
    Delivered,
    Completed,
    Disputed,
    Refunded,
    Expired,
}

impl Default for EscrowStatus {
    fn default() -> Self { EscrowStatus::Created }
}

pub const ESCROW_SEED: &[u8] = b"escrow";
pub const VAULT_SEED: &[u8] = b"vault";
