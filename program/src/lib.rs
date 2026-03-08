//! Record program
#![deny(missing_docs)]

mod entrypoint;
pub mod error;
pub mod instruction;
pub mod processor;
pub mod state;

// Export current SDK types for downstream users building with a different SDK
// version
pub use {
    trezoa_account_info, trezoa_address, trezoa_instruction, trezoa_msg, trezoa_program_entrypoint,
    trezoa_program_error, trezoa_program_pack,
};

trezoa_address::declare_id!("recr1L3PCGKLbckBqMNcJhuuyU1zgo8nBhfLVsJNwr5");
