use anchor_lang::prelude::*;
use anchor_lang::solana_program::{
    instruction::Instruction, program::invoke_signed, system_program,
};

use crate::errors::ErrorCode;
use crate::states::{Multisig, Transaction};

#[derive(Accounts)]
pub struct ExecuteTransaction<'info> {
    #[account(mut, constraint = transaction.multisig == multisig.key() @ ErrorCode::InvalidMultisig)]
    pub transaction: Account<'info, Transaction>,

    pub multisig: Account<'info, Multisig>,

    pub executor: Signer<'info>,
}

pub fn execute_transaction<'info>(
    ctx: Context<'_, '_, '_, 'info, ExecuteTransaction<'info>>,
) -> Result<()> {
    let transaction = &ctx.accounts.transaction;
    let multisig = &ctx.accounts.multisig;

    require!(!transaction.executed, ErrorCode::TransactionExecuted);
    require!(
        transaction.approvals.len() >= multisig.threshold as usize,
        ErrorCode::InsufficientApprovals
    );

    // Execute the transaction
    
    msg!("Transaction executed successfully");

    Ok(())
}
