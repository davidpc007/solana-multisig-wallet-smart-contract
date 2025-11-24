use anchor_lang::prelude::*;

use crate::{
    errors::ErrorCode,
    states::{Multisig, Transaction},
};

#[derive(Accounts)]
pub struct ApproveTransaction<'info> {
    #[account(mut)]
    pub transaction: Account<'info, Transaction>,

    #[account(
        constraint = transaction.multisig == multisig.key() @ ErrorCode::InvalidMultisig
    )]
    pub multisig: Account<'info, Multisig>,

    pub approver: Signer<'info>,
}

pub fn approve_transaction(ctx: Context<ApproveTransaction>) -> Result<()> {
    let transaction = &mut ctx.accounts.transaction;
    let multisig = &ctx.accounts.multisig;
    let approver = ctx.accounts.approver.key();

    require!(!transaction.executed, ErrorCode::TransactionExecuted);
    require!(multisig.signers.contains(&approver), ErrorCode::NotASigner);
    require!(
        !transaction.approvals.contains(&approver),
        ErrorCode::AlreadyApproved
    );

    transaction.approvals.push(approver);

    msg!("Transaction approved by: {}", approver);
    msg!(
        "Approvals: {}/{}",
        transaction.approvals.len(),
        multisig.threshold
    );

    Ok(())
}
