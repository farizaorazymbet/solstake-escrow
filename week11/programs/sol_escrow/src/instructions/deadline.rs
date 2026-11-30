use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Transfer};
use crate::state::*;
use crate::error::EscrowError;

#[derive(Accounts)]
pub struct CheckDeadline<'info> {
    pub caller: Signer<'info>,
    #[account(mut,
        constraint = escrow.status == EscrowStatus::Funded || escrow.status == EscrowStatus::Delivered @ EscrowError::InvalidStatus)]
    pub escrow: Account<'info, EscrowAccount>,
    #[account(mut, seeds = [VAULT_SEED, escrow.key().as_ref()], bump = escrow.vault_bump)]
    pub vault: Account<'info, TokenAccount>,
    #[account(mut, token::mint = escrow.token_mint)]
    pub buyer_token_account: Account<'info, TokenAccount>,
    pub token_program: Program<'info, Token>,
}

pub fn handler(ctx: Context<CheckDeadline>) -> Result<()> {
    let clock = Clock::get()?;
    let escrow = &mut ctx.accounts.escrow;
    require!(clock.unix_timestamp >= escrow.deadline, EscrowError::DeadlineNotReached);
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
    escrow.status = EscrowStatus::Expired;
    msg!("Deadline expired, {} returned to buyer", amount);
    Ok(())
}
