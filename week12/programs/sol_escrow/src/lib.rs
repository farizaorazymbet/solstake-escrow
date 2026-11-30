use anchor_lang::prelude::*;

declare_id!("EscW7rXb4LTpSVzVQ8yH9kP2NmF6j3dXcRvAz4TqWnEu");

pub mod state;
pub mod error;
pub mod instructions;

use instructions::*;

#[program]
pub mod sol_escrow {
    use super::*;

    pub fn initialize_escrow(
        ctx: Context<InitializeEscrow>,
        escrow_id: u64,
        amount: u64,
        deadline: i64,
    ) -> Result<()> {
        instructions::initialize::handler(ctx, escrow_id, amount, deadline)
    }

    pub fn fund_escrow(ctx: Context<FundEscrow>) -> Result<()> {
        instructions::fund::handler(ctx)
    }

    pub fn confirm_delivery(ctx: Context<ConfirmDelivery>) -> Result<()> {
        instructions::deliver::handler(ctx)
    }

    pub fn release_funds(ctx: Context<ReleaseFunds>) -> Result<()> {
        instructions::release::handler(ctx)
    }

    pub fn open_dispute(ctx: Context<OpenDispute>) -> Result<()> {
        instructions::dispute::handler(ctx)
    }

    pub fn resolve_dispute(ctx: Context<ResolveDispute>, buyer_pct: u8) -> Result<()> {
        instructions::resolve::handler(ctx, buyer_pct)
    }

    pub fn refund(ctx: Context<Refund>) -> Result<()> {
        instructions::refund::handler(ctx)
    }

    pub fn check_deadline(ctx: Context<CheckDeadline>) -> Result<()> {
        instructions::deadline::handler(ctx)
    }
}
