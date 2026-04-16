use anchor_lang::prelude::*;

declare_id!("3aqQHq9Z3TuNDAsFjqteg2S1rxA8sSBe8G2ZfMPtj4nB");

#[program]
pub mod first_project {
    use super::*;

    pub fn hello(_ctx: Context<Hello>) -> Result<()> {
        msg!("Hello World!");
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Hello {}