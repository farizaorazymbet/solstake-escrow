use anchor_lang::prelude::*;
use crate::state::*;
use crate::error::EscrowError;

#[derive(Accounts)]
pub struct ConfirmDelivery<'info> {
    pub seller: Signer<'info>,
    #[account(mut, has_one = seller @ EscrowError::OnlySeller,
        constraint = escrow.status == EscrowStatus::Funded @ EscrowError::InvalidStatus)]
    pub escrow: Account<'info, EscrowAccount>,
}

pub fn handler(ctx: Context<ConfirmDelivery>) -> Result<()> {
    ctx.accounts.escrow.status = EscrowStatus::Delivered;
    msg!("Delivery confirmed by seller");
    Ok(())
}
