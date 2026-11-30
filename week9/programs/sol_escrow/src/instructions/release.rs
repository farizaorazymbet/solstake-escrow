use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Transfer};
use crate::state::*;
use crate::error::EscrowError;

#[derive(Accounts)]
pub struct ReleaseFunds<'info> {
    pub buyer: Signer<'info>,
    #[account(mut, has_one = buyer @ EscrowError::OnlyBuyer,
        constraint = escrow.status == EscrowStatus::Delivered @ EscrowError::InvalidStatus)]
    pub escrow: Account<'info, EscrowAccount>,
    #[account(mut, seeds = [VAULT_SEED, escrow.key().as_ref()], bump = escrow.vault_bump)]
    pub vault: Account<'info, TokenAccount>,
    #[account(mut, token::mint = escrow.token_mint)]
    pub seller_token_account: Account<'info, TokenAccount>,
    #[account(mut, token::mint = escrow.token_mint)]
    pub platform_fee_account: Account<'info, TokenAccount>,
    pub token_program: Program<'info, Token>,
}

pub fn handler(ctx: Context<ReleaseFunds>) -> Result<()> {
    let escrow = &mut ctx.accounts.escrow;
    let amount = escrow.funded_amount;
    let fee = (amount as u128 * escrow.platform_fee_bps as u128 / 10_000) as u64;
    let seller_amount = amount - fee;
    let escrow_id_bytes = escrow.escrow_id.to_le_bytes();
    let seeds: &[&[u8]] = &[
        ESCROW_SEED,
        escrow.buyer.as_ref(),
        escrow.seller.as_ref(),
        &escrow_id_bytes,
        &[escrow.bump],
    ];
    let signer = &[seeds];
    token::transfer(CpiContext::new_with_signer(ctx.accounts.token_program.to_account_info(), Transfer {
        from: ctx.accounts.vault.to_account_info(),
        to: ctx.accounts.seller_token_account.to_account_info(),
        authority: ctx.accounts.escrow.to_account_info(),
    }, signer), seller_amount)?;
    if fee > 0 {
        token::transfer(CpiContext::new_with_signer(ctx.accounts.token_program.to_account_info(), Transfer {
            from: ctx.accounts.vault.to_account_info(),
            to: ctx.accounts.platform_fee_account.to_account_info(),
            authority: ctx.accounts.escrow.to_account_info(),
        }, signer), fee)?;
    }
    escrow.status = EscrowStatus::Completed;
    msg!("Released: {} to seller, {} fee", seller_amount, fee);
    Ok(())
}
