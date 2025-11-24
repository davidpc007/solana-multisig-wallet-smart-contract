use anchor_lang::prelude::*;

pub mod errors;
pub mod instructions;
pub mod states;

use instructions::*;
use states::*;

declare_id!("13znVHvGHzKuCngmHHFwtdYHEn42NdKAQu2nGJDq9oc6");

#[program]
pub mod solana_multi_sig_wallet {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>, threshold: u8, signers: Vec<Pubkey>) -> Result<()> {
        initialize::initialize(ctx, threshold, signers)?;
        Ok(())
    }

    pub fn create_transaction(
        ctx: Context<CreateTransaction>,
        instructions: Vec<InstructionData>,
        description: Option<String>,
    ) -> Result<()> {
        create_transaction::create_transaction(ctx, instructions, description)?;
        Ok(())
    }

    pub fn approve_transaction(ctx: Context<ApproveTransaction>) -> Result<()> {
        approve_transaction::approve_transaction(ctx)?;
        Ok(())
    }

    pub fn execute_transaction<'info>(
        ctx: Context<'_, '_, '_, 'info, ExecuteTransaction<'info>>,
    ) -> Result<()> {
        execute_transaction::execute_transaction(ctx)?;
        Ok(())
    }

    pub fn add_signer(ctx: Context<AddSigner>, new_signer: Pubkey) -> Result<()> {
        add_signer::add_signer(ctx, new_signer)?;
        Ok(())
    }
    pub fn remove_signer(ctx: Context<RemoveSigners>, signer_to_remove: Pubkey) -> Result<()> {
        remove_signer::remove_signer(ctx, signer_to_remove)?;
        Ok(())
    }

    pub fn update_threshold(ctx: Context<UpdateThreshold>, new_threshold: u8) -> Result<()> {
        update_threshold::update_threshold(ctx, new_threshold)?;
        Ok(())
    }
}
