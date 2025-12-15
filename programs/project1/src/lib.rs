use anchor_lang::prelude::*;

declare_id!("5Xu4TRDUHQQxzzgL2jCionyeSy8VP1UtwFQVMn9Bcg7s");

#[program]
pub mod project1 {
    use super::*;

    pub fn initialize_favorite(
            ctx: Context<CreateFavorite>,
            number: u64,
            color: String,
            hobbies: Vec<String>,
    ) -> Result<()> {
        msg!("Greetings from {}", ctx.program_id);
        let user_pub_key = ctx.accounts.signer.key();

        msg!("User {}'s favorite number is {}, favorite color is {}, and theit hobbies are {:#?}",
            user_pub_key,
            number,
            color,
            hobbies,
        );

        ctx.accounts.favorite.set_inner(
            Favorite {
                number,
                color,
                hobbies,
            }
        );



        Ok(())
    }
}

#[derive(Accounts)]
pub struct CreateFavorite<'info> {
    #[account(mut)]
    pub signer: Signer<'info>,
    #[account(
        init,
        payer = signer,
        space = 8 + Favorite::INIT_SPACE,
        seeds = [
            b"favorite",
            signer.key().as_ref(),
        ],
        bump
    )]
    pub favorite: Account<'info, Favorite>,
    pub system_program: Program<'info, System>,
}

#[account]
#[derive(InitSpace)]
pub struct Favorite{
    pub number: u64,
    #[max_len(50)]
    pub color: String,
    #[max_len(5, 50)]
    pub hobbies: Vec<String>,
}
