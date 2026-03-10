//! Minimal Solana program entrypoint that logs a greeting when invoked.

use solana_client as _;
use solana_program::{
    account_info::AccountInfo, entrypoint, entrypoint::ProgramResult, msg, pubkey::Pubkey,
};
use solana_sdk as _;

entrypoint!(process_instruction);

/// Logs a greeting for each instruction invocation.
///
/// # Errors
///
/// This implementation currently returns `Ok(())` for all inputs.
#[inline]
pub fn process_instruction(
    _program_id: &Pubkey,
    _accounts: &[AccountInfo<'_>],
    _instruction_data: &[u8],
) -> ProgramResult {
    msg!("Hello, Solana!");
    Ok(())
}
