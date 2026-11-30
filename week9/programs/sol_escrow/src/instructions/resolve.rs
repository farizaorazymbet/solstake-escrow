use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Transfer};
use crate::state::*;
use crate::error::EscrowError;

#[derive(Accounts)]
pub struct ResolveDispute<'info> {
    pub arbiter: Signer<'info>,
    #[account(mut, has_one = arbiter @ EscrowError::OnlyArbiter,
        constraint = escrow.status == EscrowStatus::Disputed @ EscrowError::InvalidStatus)]
    pub escrow: Account<'info, EscrowAccount>,
    #[account(mut, seeds = [VAULT_SEED, escrow.key().as_ref()], bump = escrow.vault_bump)]
    pub vault: Account<'info, TokenAccount>,
    #[account(mut, token::mint = escrow.token_mint)]
    pub buyer_token_account: Account<'info, TokenAccount>,
    #[account(mut, token::mint = escrow.token_mint)]
    pub seller_token_account: Account<'info, TokenAccount>,
    pub token_program: Program<'info, Token>,
}

pub fn handler(ctx: Context<ResolveDispute>, buyer_pct: u8) -> Result<()> {
    require!(buyer_pct <= 100, EscrowError::InvalidPercentage);
    let escrow = &mut ctx.accounts.escrow;
    let amount = escrow.funded_amount;
    let buyer_share = (amount as u128 * buyer_pct as u128 / 100) as u64;
    let seller_share = amount - buyer_share;
    let escrow_id_bytes = escrow.escrow_id.to_le_bytes();
    let seeds: &[&[u8]] = &[
        ESCROW_SEED,
        escrow.buyer.as_ref(),
        escrow.seller.as_ref(),
        &escrow_id_bytes,
        &[escrow.bump],
    ];
    let signer = &[seeds];
    if buyer_share > 0 {
        token::transfer(CpiContext::new_with_signer(ctx.accounts.token_program.to_account_info(), Transfer {
            from: ctx.accounts.vault.to_account_info(),
            to: ctx.accounts.buyer_token_account.to_account_info(),
            authority: ctx.accounts.escrow.to_account_info(),
        }, signer), buyer_share)?;
    }
    if seller_share > 0 {
        token::transfer(CpiContext::new_with_signer(ctx.accounts.token_program.to_account_info(), Transfer {
            from: ctx.accounts.vault.to_account_info(),
            to: ctx.accounts.seller_token_account.to_account_info(),
            authority: ctx.accounts.escrow.to_account_info(),
        }, signer), seller_share)?;
    }
    escrow.status = if buyer_pct == 100 { EscrowStatus::Refunded } else { EscrowStatus::Completed };
    msg!("Dispute resolved: {}% buyer, {}% seller", buyer_pct, 100 - buyer_pct);
    Ok(())
}
