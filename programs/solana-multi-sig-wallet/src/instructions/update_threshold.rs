use anchor_lang::prelude::*;

use crate::{ errors::ErrorCode, states::Multisig };

#[derive(Accounts)]
pub struct UpdateThreshold<'info> {
    #[account(
        mut,
        seeds = [b"multisig", multisig.owner.as_ref()],
        bump = multisig.bump
    )]
    pub multisig: Account<'info, Multisig>,

    pub authority: Signer<'info>,
}

pub fn update_threshold(ctx: Context<UpdateThreshold>, new_threshold: u8) -> Result<()> {
    let multisig = &mut ctx.accounts.multisig;

    require!(
        new_threshold > 0 && new_threshold <= (multisig.signers.len() as u8),
        ErrorCode::InvalidThreshold
    );

    multisig.threshold = new_threshold;

    msg!("Threshold updated to: {}", new_threshold);

    Ok(())
}
