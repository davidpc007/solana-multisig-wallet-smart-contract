use anchor_lang::prelude::*;

#[account]
pub struct Multisig {
    pub owner: Pubkey,
    pub threshold: u8,
    pub signers: Vec<Pubkey>,
    pub bump: u8,
    pub transaction_count: u64,
}

impl Multisig {
    pub const LEN: usize = 32 + 1 + 4 + 32 * 16 + 1 + 8;
}

#[account]
pub struct Transaction {
    pub multisig: Pubkey,
    pub proposer: Pubkey,
    pub instructions: Vec<InstructionData>,
    pub description: Option<String>,
    pub executed: bool,
    pub approvals: Vec<Pubkey>,
    pub bump: u8,
}

impl Transaction {
    pub const LEN: usize = 32 + 32 + 4 + 200 * 5 + 1 + 4 + 1 + 4 + 32 * 16 + 1;
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
pub struct InstructionData {
    pub program_id: Pubkey,
    pub accounts: Vec<AccountMetaData>,
    pub data: Vec<u8>,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
pub struct AccountMetaData {
    pub pubkey: Pubkey,
    pub is_signer: bool,
    pub is_writable: bool,
}
