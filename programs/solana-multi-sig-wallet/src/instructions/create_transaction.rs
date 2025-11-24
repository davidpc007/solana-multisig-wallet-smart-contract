use anchor_lang::prelude::*;

use crate::{ errors::ErrorCode, states::{ InstructionData, Multisig, Transaction } };

#[derive(Accounts)]
pub struct CreateTransaction<'info> {
    #[account(
        init,
        payer = proposer,
        space = 8 + Transaction::LEN,
        seeds = [
            b"transaction",
            multisig.key().as_ref(),
            &multisig.transaction_count.to_le_bytes(),
        ],
        bump
    )]
    pub transaction: Account<'info, Transaction>,

    #[account(mut)]
    pub multisig: Account<'info, Multisig>,

    #[account(mut)]
    pub proposer: Signer<'info>,

    pub system_program: Program<'info, System>,
}

pub fn create_transaction(
    ctx: Context<CreateTransaction>,
    instructions: Vec<InstructionData>,
    description: Option<String>
) -> Result<()> {
    let transaction = &mut ctx.accounts.transaction;
    let multisig = &mut ctx.accounts.multisig;
    let bump = ctx.bumps.transaction;

    require!(multisig.signers.contains(&ctx.accounts.proposer.key()), ErrorCode::NotASigner);

    transaction.multisig = multisig.key();
    transaction.proposer = ctx.accounts.proposer.key();
    transaction.instructions = instructions;
    transaction.description = description;
    transaction.executed = false;
    transaction.approvals = vec![ctx.accounts.proposer.key()];
    transaction.bump = bump;

    multisig.transaction_count += 1;

    msg!("Transaction created with ID: {}", multisig.transaction_count - 1);
    msg!("Transaction created by: {}", ctx.accounts.proposer.key());
    msg!("Approvals: 1/{}", multisig.threshold);

    Ok(())
}
