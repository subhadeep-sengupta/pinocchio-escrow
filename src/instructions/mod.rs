pub mod make;
pub use make::*;

pub mod refund;
pub use refund::*;

use pinocchio::error::ProgramError;

pub enum EscrowInstructions {
    Make = 0,
    Refund = 2,
}

impl TryFrom<&u8> for EscrowInstructions {
    type Error = ProgramError;

    fn try_from(value: &u8) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(EscrowInstructions::Make),
            2 => Ok(EscrowInstructions::Refund),
            _ => Err(ProgramError::InvalidInstructionData),
        }
    }
}
