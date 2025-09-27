//-------------------------------------------------------------------------------
///
/// TASK: Implement the withdraw functionality for the on-chain vault
/// 
/// Requirements:
/// - Verify that the vault is not locked
/// - Verify that the vault has enough balance to withdraw
/// - Transfer lamports from vault to vault authority
/// - Emit a withdraw event after successful transfer
/// 
///-------------------------------------------------------------------------------

use anchor_lang::prelude::*;
use crate::state::Vault;
use crate::errors::VaultError;
use crate::events::WithdrawEvent;

#[derive(Accounts)]
pub struct Withdraw<'info> {
    #[account(mut)]
    pub vault_authority: Signer<'info>,

    #[account(
        mut,
        has_one = vault_authority,
        seeds = [b"vault", vault_authority.key().as_ref()],
        bump,
        constraint = !vault.locked @ VaultError::VaultLocked
    )]
    pub vault: Account<'info, Vault>,
}

pub fn _withdraw(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
    let vault_balance = ctx.accounts.vault.to_account_info().lamports();
    let rent_exempt_minimum = Rent::get()?.minimum_balance(ctx.accounts.vault.to_account_info().data_len());
    
    require!(
        vault_balance.saturating_sub(amount) >= rent_exempt_minimum,
        VaultError::InsufficientBalance
    );

    **ctx.accounts.vault.to_account_info().try_borrow_mut_lamports()? -= amount;
    **ctx.accounts.vault_authority.to_account_info().try_borrow_mut_lamports()? += amount;
    
    emit!(WithdrawEvent {
        amount,
        vault_authority: *ctx.accounts.vault_authority.key,
        vault: ctx.accounts.vault.key(),
    });

    Ok(())
}