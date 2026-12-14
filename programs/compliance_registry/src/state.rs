use anchor_lang::prelude::*;

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum KycStatus {
    Pending,
    Approved,
    Rejected,
    Revoked,
}

#[account]
pub struct ComplianceStatus {
    pub wallet: Pubkey,
    pub authority: Pubkey,
    pub status: KycStatus,
    pub valid_until: i64,
}

impl ComplianceStatus {
    pub const LEN: usize = 8 + 32 + 32 + 1 + 8;
}
