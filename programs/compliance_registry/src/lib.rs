use anchor_lang::prelude::*;
// Import all modules containing our program logic
pub mod state;
pub mod errors;
pub mod instructions;
pub mod processor;

// Import the Contexts and Handlers from the instructions and processor modules
use instructions::*;
use processor::*;


declare_id!("JEEVeRJogpj7RZ392sDefdB4azxpTFLF2oQwBwxxDtvU");

#[program]
pub mod compliance_registry {
    use super::*;

    // --- KYC/Compliance Registry Instructions ---
    
    // Instruction to create a new ComplianceStatus PDA for a wallet.
    pub fn initialize_compliance_status(
        ctx: Context<InitializeComplianceStatus>,
        status: state::KycStatus,
        valid_until: i64,
    ) -> Result<()> {
        instructions::initialize_compliance_status(ctx, status, valid_until)
    }

    // Instruction to update an existing ComplianceStatus PDA (e.g., renewal or revocation).
    pub fn update_compliance_status(
        ctx: Context<UpdateComplianceStatus>,
        new_status: state::KycStatus,
        new_valid_until: i64,
    ) -> Result<()> {
        instructions::update_compliance_status(ctx, new_status, new_valid_until)
    }

    pub fn transfer_hook(ctx: Context<TransferHookContext>, amount: u64) -> Result<()> {
        processor::transfer_hook(ctx, amount)
    }
}
