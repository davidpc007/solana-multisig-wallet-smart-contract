use anchor_lang::prelude::*;

use crate::{ errors::ErrorCode, states::Multisig };

#[derive(Accounts)]
pub struct AddSigner<'info> {
    #[account(
        mut,
        seeds = [b"multisig", multisig.owner.as_ref()],
        bump = multisig.bump
    )]
    pub multisig: Account<'info, Multisig>,

    pub authority: Signer<'info>,
}

pub fn add_signer(ctx: Context<AddSigner>, new_signer: Pubkey) -> Result<()> {
    let multisig = &mut ctx.accounts.multisig;

    require!(!multisig.signers.contains(&new_signer), ErrorCode::SignerAlreadyExists);
    require!(multisig.signers.len() < 16, ErrorCode::TooManySigners);

    multisig.signers.push(new_signer);

    msg!("Signer added: {}", new_signer);
    msg!("Total signers: {}", multisig.signers.len());

    Ok(())
}
