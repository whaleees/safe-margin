use anchor_lang::prelude::*;

declare_id!("4Q343WdLbf1x6wyFNrGKo5kvwSoFfTtBQ4iySk237nXu");

#[program]
pub mod smart_contract {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
