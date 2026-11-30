use anchor_lang::prelude::*;
use anchor_spl::token::{Mint, Token, TokenAccount};
use crate::state::*;
use crate::error::EscrowError;

#[derive(Accounts)]
#[instruction(escrow_id: u64)]
pub struct InitializeEscrow<'info> {
    #[account(mut)]
    pub buyer: Signer<'info>,
    /// CHECK: seller
    pub seller: UncheckedAccount<'info>,
    /// CHECK: arbiter
    pub arbiter: UncheckedAccount<'info>,
    pub token_mint: Account<'info, Mint>,
    #[account(
        init, payer = buyer,
        space = 8 + EscrowAccount::INIT_SPACE,
        seeds = [ESCROW_SEED, buyer.key().as_ref(), seller.key().as_ref(), &escrow_id.to_le_bytes()],
        bump,
    )]
    pub escrow: Account<'info, EscrowAccount>,
    #[account(
        init, payer = buyer,
        token::mint = token_mint,
        token::authority = escrow,
        seeds = [VAULT_SEED, escrow.key().as_ref()],
        bump,
    )]
    pub vault: Account<'info, TokenAccount>,
    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, Token>,
    pub rent: Sysvar<'info, Rent>,
}

pub fn handler(ctx: Context<InitializeEscrow>, escrow_id: u64, amount: u64, deadline: i64) -> Result<()> {
    require!(amount > 0, EscrowError::ZeroAmount);
    let clock = Clock::get()?;
    require!(deadline > clock.unix_timestamp, EscrowError::DeadlineInPast);
    let e = &mut ctx.accounts.escrow;
    e.buyer = ctx.accounts.buyer.key();
    e.seller = ctx.accounts.seller.key();
    e.arbiter = ctx.accounts.arbiter.key();
    e.token_mint = ctx.accounts.token_mint.key();
    e.escrow_id = escrow_id;
    e.amount = amount;
    e.funded_amount = 0;
    e.status = EscrowStatus::Created;
    e.created_at = clock.unix_timestamp;
    e.deadline = deadline;
    e.platform_fee_bps = 100;
    e.bump = ctx.bumps.escrow;
    e.vault_bump = ctx.bumps.vault;
    msg!("Escrow {} created: {} -> {}", escrow_id, e.buyer, e.seller);
    Ok(())
}
