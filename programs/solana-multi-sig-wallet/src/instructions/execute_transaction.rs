use anchor_lang::prelude::*;
use anchor_lang::solana_program::{instruction::Instruction, program::invoke_signed};

use crate::errors::ErrorCode;
use crate::states::{Multisig, Transaction};

#[derive(Accounts)]
pub struct ExecuteTransaction<'info> {
    #[account(mut)]
    pub transaction: Account<'info, Transaction>,

    pub multisig: Account<'info, Multisig>,

    pub executor: Signer<'info>,
}

pub fn execute_transaction(ctx: Context<ExecuteTransaction>) -> Result<()> {
    let transaction = &ctx.accounts.transaction;
    let multisig = &ctx.accounts.multisig;

    require!(!transaction.executed, ErrorCode::TransactionExecuted);
    require!(
        transaction.approvals.len() >= multisig.threshold as usize,
        ErrorCode::InsufficientApprovals
    );

    // Convert InstructionData back to Instruction
    let instructions: Vec<Instruction> = transaction
        .instructions
        .iter()
        .map(|ix_data| Instruction {
            program_id: ix_data.program_id,
            accounts: ix_data
                .accounts
                .iter()
                .map(|acc_meta| AccountMeta {
                    pubkey: acc_meta.pubkey,
                    is_signer: acc_meta.is_signer,
                    is_writable: acc_meta.is_writable,
                })
                .collect(),
            data: ix_data.data.clone(),
        })
        .collect();

    // Get all accounts: struct accounts + remaining accounts (like recipient)
    // Simple approach: collect all accounts into a Vec
    let struct_accounts = ctx.accounts.to_account_infos();
    let remaining = ctx.remaining_accounts;
    let mut all_accounts = Vec::with_capacity(struct_accounts.len() + remaining.len());

    // Copy AccountInfo structs (they're just pointers, safe to copy in Solana)
    // In Solana, all accounts are valid for the entire program execution
    unsafe {
        for account in struct_accounts {
            let copied: AccountInfo = std::mem::transmute_copy(&account);
            all_accounts.push(copied);
        }
        for account in remaining {
            let copied: AccountInfo = std::mem::transmute_copy(&account);
            all_accounts.push(copied);
        }
    }

    // Execute each instruction
    for (idx, instruction) in instructions.iter().enumerate() {
        msg!(
            "Executing instruction {} of {}",
            idx + 1,
            instructions.len()
        );

        // Sign with the multisig PDA
        let multisig_seeds = &[b"multisig", multisig.owner.as_ref(), &[multisig.bump]];
        let multisig_signer = &[&multisig_seeds[..]];

        // Execute the instruction (e.g., transfer SOL from PDA to recipient)
        invoke_signed(instruction, &all_accounts, multisig_signer)?;
    }

    // Mark transaction as executed
    let transaction = &mut ctx.accounts.transaction;
    transaction.executed = true;

    msg!("Transaction executed successfully");

    Ok(())
}
