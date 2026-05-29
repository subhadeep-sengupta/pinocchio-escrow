use pinocchio::{
    AccountView, ProgramResult,
    cpi::{Seed, Signer},
    error::ProgramError,
};
use pinocchio_pubkey::derive_address;

use crate::state::Escrow;
use pinocchio_token::instructions::{CloseAccount, Transfer};

pub fn process_refund_instruction(accounts: &mut [AccountView]) -> ProgramResult {
    // Get all the accounts needed for refund instrcution
    let [
        maker,
        mint_a,
        escrow_account,
        maker_ata,
        escrow_ata,
        _associated_token_program @ ..,
    ] = accounts
    else {
        return Err(ProgramError::NotEnoughAccountKeys);
    };

    {
        let maker_ata_state = pinocchio_token::state::Account::from_account_view(maker_ata)?;
        if maker_ata_state.owner() != maker.address() {
            return Err(ProgramError::IllegalOwner);
        }
        if maker_ata_state.mint() != mint_a.address() {
            return Err(ProgramError::InvalidAccountData);
        }
    }

    let escrow_bump = {
        let escrow_state = Escrow::from_account_info(escrow_account)?;
        if escrow_state.maker().as_array() != maker.address().as_array() {
            return Err(ProgramError::InvalidAccountData);
        }
        escrow_state.bump
    };

    let seeds: [&[u8]; 3] = [b"escrow", maker.address().as_array(), &[escrow_bump]];
    let escrow_pda = derive_address(&seeds, None, crate::ID.as_array());

    if escrow_pda != *escrow_account.address().as_array() {
        return Err(ProgramError::InvalidAccountData);
    }

    let amount_to_give = {
        let escrow_state = Escrow::from_account_info(escrow_account)?;
        escrow_state.amount_to_give()
    };

    // Get the escrow seeds
    let bump_bytes = [escrow_bump];
    let seeds = &[
        Seed::from(b"escrow"),
        Seed::from(maker.address().as_ref()),
        Seed::from(bump_bytes.as_ref()),
    ];

    let signers = Signer::from(seeds);

    Transfer::new(escrow_ata, maker_ata, escrow_account, amount_to_give)
        .invoke_signed(&[signers])?;

    let signers = Signer::from(seeds);

    CloseAccount::new(escrow_ata, maker, escrow_account).invoke_signed(&[signers])?;

    let escrow_lamports = escrow_account.lamports();
    maker.set_lamports(maker.lamports() + escrow_lamports);
    escrow_account.set_lamports(0);

    escrow_account.close()?;
    Ok(())
}
