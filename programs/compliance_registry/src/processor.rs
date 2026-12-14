use anchor_lang::prelude::*;
use crate::state::*;

#[derive(Accounts)]
pub struct TransferHookContext<'info> {
    /// CHECK: Validated by the Token-2022 runtime.
    pub mint: AccountInfo<'info>,
    /// CHECK: Validated by the Token-2022 runtime.
    pub source: AccountInfo<'info>,
    /// CHECK: Validated by the Token-2022 runtime.
    pub destination: AccountInfo<'info>,
    pub authority: Signer<'info>,
    #[account(
        seeds = [b"compliance_status", authority.key().as_ref()],
        bump,
        constraint = source_status.status == KycStatus::Approved,
    )]
    pub source_status: Account<'info, ComplianceStatus>,
    #[account(
        seeds = [b"compliance_status", destination.key().as_ref()],
        bump,
        constraint = destination_status.status == KycStatus::Approved,
    )]
    pub destination_status: Account<'info, ComplianceStatus>,
}


// --- THE TRANSFER HOOK FUNCTION ---
// This function is executed by the Solana runtime *before* the token transfer happens.
pub fn transfer_hook(ctx: Context<TransferHookContext>, _amount: u64) -> Result<()> {
    // 1. All compliance checks are handled by the constraints in TransferHookContext
    //    (e.g., source_status.is_compliant() and destination_status.is_compliant()).
    
    msg!(
        "Transfer permitted: Source ({}) and Destination ({}) wallets are compliant.",
        ctx.accounts.authority.key(),
        ctx.accounts.destination.key()
    );
    
    // 2. Add custom logic here for more detailed checks if necessary.
    //    Example: Check if the token amount exceeds a regulatory limit.
    //    Example: Check against an on-chain Blocklist/Sanctions list.
    
    Ok(())
}
