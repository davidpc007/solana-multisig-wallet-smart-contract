use anchor_lang::prelude::*;

#[error_code]
pub enum ErrorCode {
    #[msg("Invalid multisig")]
    InvalidMultisig,

    #[msg("Invalid threshold")]
    InvalidThreshold,

    #[msg("Too many signers (max 16)")]
    TooManySigners,

    #[msg("No signers provided")]
    NoSigners,

    #[msg("Not a signer")]
    NotASigner,

    #[msg("Transaction already executed")]
    TransactionExecuted,

    #[msg("Already approved")]
    AlreadyApproved,

    #[msg("Insufficient approvals")]
    InsufficientApprovals,

    #[msg("Signer already exists")]
    SignerAlreadyExists,

    #[msg("Signer not found")]
    SignerNotFound,

    #[msg("Cannot remove last signer")]
    CannotRemoveLastSigner,

    #[msg("Threshold too high")]
    ThresholdTooHigh,
}
