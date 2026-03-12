use anchor_lang::prelude::*;

// Tu nuevo ID de programa
declare_id!("CUzHPhH6WCYgL7Y8rKw2K3skBsi5fGwh4Le6Cs1y5KeD");

#[program]
pub mod skill_certifier {
    use super::*;

    pub fn issue_badge(ctx: Context<IssueBadge>, skill_name: String, level: u8) -> Result<()> {
        let badge = &mut ctx.accounts.badge_account;
        
        require!(skill_name.len() <= 30, SkillError::NameTooLong);
        require!(level <= 100, SkillError::InvalidLevel);

        badge.authority = ctx.accounts.authority.key();
        badge.student = ctx.accounts.student.key();
        badge.skill_name = skill_name;
        badge.level = level;
        badge.issued_at = Clock::get()?.unix_timestamp;
        
        msg!("Certificación emitida exitosamente");
        Ok(())
    }

    pub fn update_level(ctx: Context<UpdateLevel>, new_level: u8) -> Result<()> {
        let badge = &mut ctx.accounts.badge_account;
        require!(new_level <= 100, SkillError::InvalidLevel);

        badge.level = new_level;
        badge.issued_at = Clock::get()?.unix_timestamp;
        
        Ok(())
    }

    pub fn revoke_badge(_ctx: Context<RevokeBadge>) -> Result<()> {
        msg!("Certificación revocada.");
        Ok(())
    }
}

#[derive(Accounts)]
#[instruction(skill_name: String)]
pub struct IssueBadge<'info> {
    #[account(
        init, 
        payer = authority, 
        space = 8 + 32 + 32 + 34 + 1 + 8, 
        seeds = [b"badge", student.key().as_ref(), skill_name.as_bytes()], 
        bump
    )]
    pub badge_account: Account<'info, SkillBadge>,
    #[account(mut)]
    pub authority: Signer<'info>,
    pub student: SystemAccount<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct UpdateLevel<'info> {
    #[account(
        mut, 
        seeds = [b"badge", badge_account.student.as_ref(), badge_account.skill_name.as_bytes()], 
        bump,
        has_one = authority @ SkillError::Unauthorized
    )]
    pub badge_account: Account<'info, SkillBadge>,
    pub authority: Signer<'info>,
}

#[derive(Accounts)]
pub struct RevokeBadge<'info> {
    #[account(
        mut, 
        close = authority, 
        seeds = [b"badge", badge_account.student.as_ref(), badge_account.skill_name.as_bytes()], 
        bump,
        has_one = authority @ SkillError::Unauthorized
    )]
    pub badge_account: Account<'info, SkillBadge>,
    #[account(mut)]
    pub authority: Signer<'info>,
}

#[account]
pub struct SkillBadge {
    pub authority: Pubkey,
    pub student: Pubkey,
    pub skill_name: String,
    pub level: u8,
    pub issued_at: i64,
}

#[error_code]
pub enum SkillError {
    #[msg("El nombre es demasiado largo.")]
    NameTooLong,
    #[msg("El nivel debe ser entre 0 y 100.")]
    InvalidLevel,
    #[msg("Solo el emisor puede modificar esto.")]
    Unauthorized,
}