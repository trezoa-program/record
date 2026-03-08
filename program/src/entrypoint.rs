//! Program entrypoint

#![cfg(all(target_os = "trezoa", not(feature = "no-entrypoint")))]

use {
    trezoa_account_info::AccountInfo, trezoa_address::Address, trezoa_program_error::ProgramResult,
    trezoa_security_txt::security_txt,
};

trezoa_program_entrypoint::entrypoint!(process_instruction);
fn process_instruction(
    program_id: &Address,
    accounts: &[AccountInfo],
    instruction_data: &[u8],
) -> ProgramResult {
    crate::processor::process_instruction(program_id, accounts, instruction_data)
}

security_txt! {
    // Required fields
    name: "TPL Record",
    trezoa_url: "https://trezoa-program.com/record",
    contacts: "link:https://github.com/trezoa-program/record/security/advisories/new,mailto:security@trezoa.xyz,discord:https://trezoa.com/discord",
    policy: "https://github.com/trezoa-program/record/blob/main/SECURITY.md",

    // Optional Fields
    preferred_languages: "en",
    source_code: "https://github.com/trezoa-program/record/tree/main/program"
}
