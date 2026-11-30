use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Transfer};
use crate::state::*;
use crate::error::EscrowError;

#[derive(Accounts)]
pub struct Refund<'info> {
    pub seller: Signer<'info>,
    #[account(mut, has_one = seller @ EscrowError::OnlySeller,
        constraint = escrow.status == EscrowStatus::Funded @ EscrowError::InvalidStatus)]
    pub escrow: Account<'info, EscrowAccount>,
    #[account(mut, seeds = [VAULT_SEED, escrow.key().as_ref()], bump = escrow.vault_bump)]
    pub vault: Account<'info, TokenAccount>,
    #[account(mut, token::mint = escrow.token_mint)]
    pub buyer_token_account: Account<'info, TokenAccount>,
    pub token_program: Program<'info, Token>,
}

pub fn handler(ctx: Context<Refund>) -> Result<()> {
    let escrow = &mut ctx.accounts.escrow;
    let amount = escrow.funded_amount;
    let escrow_id_bytes = escrow.escrow_id.to_le_bytes();
    let seeds: &[&[u8]] = &[
        ESCROW_SEED,
        escrow.buyer.as_ref(),
        escrow.seller.as_ref(),
        &escrow_id_bytes,
        &[escrow.bump],
    ];
    token::transfer(CpiContext::new_with_signer(ctx.accounts.token_program.to_account_info(), Transfer {
        from: ctx.accounts.vault.to_account_info(),
        to: ctx.accounts.buyer_token_account.to_account_info(),
        authority: ctx.accounts.escrow.to_account_info(),
    }, &[seeds]), amount)?;
    escrow.funded_amount = 0;
    escrow.status = EscrowStatus::Refunded;
    msg!("Refund: {} tokens returned", amount);
    Ok(())
}
