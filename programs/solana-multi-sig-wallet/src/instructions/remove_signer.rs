use anchor_lang::prelude::*;

use crate::{ errors::ErrorCode, states::Multisig };

#[derive(Accounts)]
pub struct RemoveSigners<'info> {
    #[account(
        mut,
        seeds = [b"multisig", multisig.owner.as_ref()],
        bump = multisig.bump
    )]
    pub multisig: Account<'info, Multisig>,

    pub authority: Signer<'info>,
}

pub fn remove_signer(ctx: Context<RemoveSigners>, signer_to_remove: Pubkey) -> Result<()> {
    let multisig = &mut ctx.accounts.multisig;

    require!(multisig.signers.contains(&signer_to_remove), ErrorCode::SignerNotFound);
    require!(multisig.signers.len() > 1, ErrorCode::CannotRemoveLastSigner);
    require!(
        multisig.threshold <= ((multisig.signers.len() - 1) as u8),
        ErrorCode::ThresholdTooHigh
    );

    multisig.signers.retain(|&x| x != signer_to_remove);

    msg!("Signer removed: {}", signer_to_remove);
    msg!("Total signers: {}", multisig.signers.len());

    Ok(())
}
