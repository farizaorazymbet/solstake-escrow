use anchor_lang::prelude::*;
use crate::state::*;
use crate::error::EscrowError;

#[derive(Accounts)]
pub struct OpenDispute<'info> {
    pub buyer: Signer<'info>,
    #[account(mut, has_one = buyer @ EscrowError::OnlyBuyer,
        constraint = escrow.status == EscrowStatus::Funded || escrow.status == EscrowStatus::Delivered @ EscrowError::InvalidStatus)]
    pub escrow: Account<'info, EscrowAccount>,
}

pub fn handler(ctx: Context<OpenDispute>) -> Result<()> {
    ctx.accounts.escrow.status = EscrowStatus::Disputed;
    msg!("Dispute opened by buyer");
    Ok(())
}
