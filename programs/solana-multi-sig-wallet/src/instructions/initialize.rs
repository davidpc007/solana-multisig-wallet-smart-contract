use anchor_lang::prelude::*;

use crate::{ errors::ErrorCode, states::Multisig };

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(
        init,
        payer = owner,
        space = 8 + Multisig::LEN,
        seeds = [b"multisig", owner.key().as_ref()],
        bump
    )]
    pub multisig: Account<'info, Multisig>,

    #[account(mut)]
    pub owner: Signer<'info>,

    pub system_program: Program<'info, System>,
}

pub fn initialize(ctx: Context<Initialize>, threshold: u8, signers: Vec<Pubkey>) -> Result<()> {
    require!(threshold > 0 && threshold <= (signers.len() as u8), ErrorCode::InvalidThreshold);
    require!(signers.len() <= 16, ErrorCode::TooManySigners);
    require!(signers.len() > 0, ErrorCode::NoSigners);
    let bump = ctx.bumps.multisig;

    let multisig = &mut ctx.accounts.multisig;
    multisig.threshold = threshold;
    multisig.signers = signers;
    multisig.owner = ctx.accounts.owner.key();
    multisig.bump = bump;
    multisig.transaction_count = 0;

    msg!("Multi-sig wallet initialized with threshold: {}", threshold);
    msg!("Number of signers: {}", multisig.signers.len());

    Ok(())
}
