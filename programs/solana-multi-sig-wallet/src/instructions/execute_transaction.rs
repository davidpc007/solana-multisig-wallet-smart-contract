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

    // Collect all available accounts for lookup
    let mut all_accounts: Vec<AccountInfo<'info>> = vec![
        ctx.accounts.transaction.to_account_info(),
        ctx.accounts.multisig.to_account_info(),
        ctx.accounts.executor.to_account_info(),
    ];
    all_accounts.extend_from_slice(&ctx.remaining_accounts);

    // Build a map of pubkey -> AccountInfo for efficient lookup
    let account_map: std::collections::HashMap<Pubkey, AccountInfo<'info>> = all_accounts
        .iter()
        .map(|acc| (*acc.key, acc.clone()))
        .collect();

    // Prepare multisig PDA seeds
    let multisig_seeds: &[&[u8]] = &[b"multisig", multisig.owner.as_ref(), &[multisig.bump]];

    // Execute each instruction as the multisig PDA
    for (idx, ix_data) in transaction.instructions.iter().enumerate() {
        msg!(
            "Executing instruction {} of {}",
            idx + 1,
            transaction.instructions.len()
        );

        // Reconstruct instruction with multisig PDA marked as signer
        let accounts: Vec<AccountMeta> = ix_data
            .accounts
            .iter()
            .map(|acc_meta| {
                // If this account is the multisig PDA, mark it as a signer
                // since we're signing with it via invoke_signed
                let is_signer = if acc_meta.pubkey == multisig.key() {
                    true
                } else {
                    acc_meta.is_signer
                };

                AccountMeta {
                    pubkey: acc_meta.pubkey,
                    is_signer,
                    is_writable: acc_meta.is_writable,
                }
            })
            .collect();

        // Build account list in the exact order required by the instruction
        let mut instruction_accounts: Vec<AccountInfo<'info>> = Vec::new();
        for acc_meta in &accounts {
            match account_map.get(&acc_meta.pubkey) {
                Some(account_info) => instruction_accounts.push(account_info.clone()),
                None => {
                    return Err(anchor_lang::error!(ErrorCode::InvalidMultisig));
                }
            }
        }

        // Special handling for System Program transfers from program-owned accounts
        if ix_data.program_id == system_program::ID && ix_data.data.len() >= 4 {
            // Check if it's a transfer instruction (discriminator is 2 for transfer)
            let transfer_discriminator: u32 = 2u32;
            let data_u32 = u32::from_le_bytes([
                ix_data.data[0],
                ix_data.data[1],
                ix_data.data[2],
                ix_data.data[3],
            ]);

            if data_u32 == transfer_discriminator && accounts.len() >= 2 {
                // It's a System Program transfer - handle it manually
                let from_account = &instruction_accounts[0];
                let to_account = &instruction_accounts[1];

                // Verify the from account is the multisig PDA
                require!(
                    from_account.key == &multisig.key(),
                    ErrorCode::InvalidMultisig
                );

                // Parse the lamport amount (bytes 4-12)
                if ix_data.data.len() >= 12 {
                    let lamports = u64::from_le_bytes([
                        ix_data.data[4],
                        ix_data.data[5],
                        ix_data.data[6],
                        ix_data.data[7],
                        ix_data.data[8],
                        ix_data.data[9],
                        ix_data.data[10],
                        ix_data.data[11],
                    ]);

                    // Verify sufficient balance
                    require!(
                        from_account.lamports() >= lamports,
                        ErrorCode::InvalidMultisig
                    );

                    // Transfer lamports directly
                    **from_account.try_borrow_mut_lamports()? -= lamports;
                    **to_account.try_borrow_mut_lamports()? += lamports;

                    msg!("Transferred {} lamports from multisig PDA", lamports);
                    continue;
                }
            }
        }

        let instruction = Instruction {
            program_id: ix_data.program_id,
            accounts,
            data: ix_data.data.clone(),
        };

        // Execute the instruction (e.g., transfer SOL from PDA to recipient)
        invoke_signed(&instruction, &instruction_accounts, &[multisig_seeds])?;
    }

    // Mark transaction as executed
    ctx.accounts.transaction.executed = true;

    msg!("Transaction executed successfully");

    Ok(())
}
