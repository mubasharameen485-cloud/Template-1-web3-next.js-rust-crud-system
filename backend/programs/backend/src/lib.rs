use anchor_lang::prelude::*;

// Ye ID purani hai, 'anchor keys sync' isko khud theek kar dega
declare_id!("3i12VQhi1kqCpk7qRziNGQ7EhfxZSUmEH4jdd6VkJDxg");

#[program]
pub mod backend {
    use super::*;

    // 1. CREATE
    pub fn create_profile(ctx: Context<CreateProfile>, name: String) -> Result<()> {
        require!(name.trim().chars().count() > 0, CrudError::NameEmpty);
        require!(name.trim().chars().count() <= 20, CrudError::NameTooLong);

        let profile = &mut ctx.accounts.user_profile;
        profile.authority = ctx.accounts.user.key();
        profile.name = name.clone();

        emit!(ProfileEvent {
            name: name,
            authority: ctx.accounts.user.key(),
            action: String::from("Created"),
        });
        Ok(())
    }

    // 2. UPDATE
    pub fn update_profile(ctx: Context<UpdateProfile>, new_name: String) -> Result<()> {
        require!(new_name.trim().chars().count() > 0, CrudError::NameEmpty);
        require!(new_name.trim().chars().count() <= 20, CrudError::NameTooLong);

        let profile = &mut ctx.accounts.user_profile;
        profile.name = new_name.clone();

        emit!(ProfileEvent {
            name: new_name,
            authority: ctx.accounts.authority.key(),
            action: String::from("Updated"),
        });
        Ok(())
    }

    // 3. DELETE (CLOSE)
    pub fn delete_profile(_ctx: Context<DeleteProfile>) -> Result<()> {
        Ok(())
    }
}

// ---------------------------------------------------
// ACCOUNTS VALIDATION
// ---------------------------------------------------
#[derive(Accounts)]
pub struct CreateProfile<'info> {
    #[account(init, payer = user, space = 8 + 32 + 24, seeds = [b"profile", user.key().as_ref()], bump)]
    pub user_profile: Account<'info, UserProfile>,
    #[account(mut)]
    pub user: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct UpdateProfile<'info> {
    #[account(mut, has_one = authority, seeds = [b"profile", authority.key().as_ref()], bump)]
    pub user_profile: Account<'info, UserProfile>,
    #[account(mut)]
    pub authority: Signer<'info>,
}

#[derive(Accounts)]
pub struct DeleteProfile<'info> {
    #[account(mut, close = authority, has_one = authority, seeds = [b"profile", authority.key().as_ref()], bump)]
    pub user_profile: Account<'info, UserProfile>,
    #[account(mut)]
    pub authority: Signer<'info>,
}

// ---------------------------------------------------
// SCHEMA, ERRORS & EVENTS
// ---------------------------------------------------
#[account]
pub struct UserProfile {
    pub authority: Pubkey,
    pub name: String,
}

#[error_code]
pub enum CrudError {
    #[msg("Error: Naam khali nahi ho sakta!")]
    NameEmpty,
    #[msg("Error: Naam 20 characters se lamba nahi ho sakta!")]
    NameTooLong,
}

#[event]
pub struct ProfileEvent {
    pub name: String,
    pub authority: Pubkey,
    pub action: String,
}