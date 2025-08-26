use borsh::{BorshDeserialize, BorshSerialize};
use solana_program::{
    account_info::{next_account_info, AccountInfo},
    entrypoint,
    entrypoint::ProgramResult,
    program::{invoke, invoke_signed},
    program_option::COption,
    program_pack::Pack,
    pubkey::Pubkey,
    system_instruction::create_account,
    system_program::ID as SYSTEM_PROGRAM_ID,
    sysvar::rent::Rent,
    sysvar::Sysvar,
};

solana_program::declare_id!("Aq2EAZ8i8UgKGaGzpSPhfvGxf4hkziymA4WqXrJ4NYu4");
entrypoint!(process_instruction);

#[derive(BorshSerialize, BorshDeserialize)]
pub enum ProgramInstruction {
    Initialize,
    Add { a: u64, b: u64 },
}

#[derive(BorshSerialize, BorshDeserialize)]
pub struct State {
    sum: u64,
}

impl State {
    const LEN: usize = 8;
}

pub fn process_instruction(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    instruction_data: &[u8],
) -> ProgramResult {
    let instruction = ProgramInstruction::try_from_slice(instruction_data)?;

    match instruction {
        ProgramInstruction::Initialize => {
            let accounts_iter = &mut accounts.iter();
            let state = next_account_info(accounts_iter)?;
            let payer = next_account_info(accounts_iter)?;
            let system_program = next_account_info(accounts_iter)?;

            // Validation can go here.

            let (state_pda, state_bump) =
                Pubkey::find_program_address(&[b"state", payer.key.as_ref()], program_id);

            let rent = Rent::get()?.minimum_balance(State::LEN); // 8 bytes * Rent Fee
            let space: u64 = State::LEN as u64; // 8 bytes
            invoke_signed(
                &create_account(payer.key, &state_pda, rent, space, program_id),
                &[payer.clone(), state.clone()],
                &[&[b"state", payer.key.as_ref(), &[state_bump]]],
            )?;

            let mut state_raw_bytes = state.try_borrow_mut_data()?;
            let mut state_data = State::try_from_slice(&state_raw_bytes)?;
            state_data.sum = 0;

            state_data.serialize(&mut &mut state_raw_bytes[..])?;
        }

        ProgramInstruction::Add { a, b } => {
            let accounts_iter = &mut accounts.iter();
            let payer = next_account_info(accounts_iter)?;
            let state = next_account_info(accounts_iter)?;

            // Validation can go here.

            let mut state_raw_bytes = state.try_borrow_mut_data()?;
            let mut state_data = State::try_from_slice(&state_raw_bytes)?;
            state_data.sum = a + b;

            state_data.serialize(&mut &mut state_raw_bytes[..])?;
        }
    };

    Ok(())
}
