use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Transfer};
use crate::state::*;
use crate::error::EscrowError;

#[derive(Accounts)]
pub struct FundEscrow<'info> {
    #[account(mut)]
    pub buyer: Signer<'info>,
    #[account(mut, has_one = buyer @ EscrowError::OnlyBuyer,
        constraint = escrow.status == EscrowStatus::Created @ EscrowError::InvalidStatus)]
    pub escrow: Account<'info, EscrowAccount>,
    #[account(mut, token::mint = escrow.token_mint, token::authority = buyer)]
    pub buyer_token_account: Account<'info, TokenAccount>,
    #[account(mut, seeds = [VAULT_SEED, escrow.key().as_ref()], bump = escrow.vault_bump)]
    pub vault: Account<'info, TokenAccount>,
    pub token_program: Program<'info, Token>,
}

pub fn handler(ctx: Context<FundEscrow>) -> Result<()> {
    let escrow = &mut ctx.accounts.escrow;
    let amount = escrow.amount;
    require!(ctx.accounts.buyer_token_account.amount >= amount, EscrowError::InsufficientFunds);
    token::transfer(CpiContext::new(ctx.accounts.token_program.to_account_info(), Transfer {
        from: ctx.accounts.buyer_token_account.to_account_info(),
        to: ctx.accounts.vault.to_account_info(),
        authority: ctx.accounts.buyer.to_account_info(),
    }), amount)?;
    escrow.funded_amount = amount;
    escrow.status = EscrowStatus::Funded;
    msg!("Escrow funded: {}", amount);
    Ok(())
}
