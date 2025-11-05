use anchor_lang::prelude::*;

declare_id!("UC4HC288GhS7u2DCULusEPWpJT47YtT8VdxZbhZriDJ");

pub mod state;
pub mod instructions;
pub mod errors;

use instructions::*;

#[program]
pub mod staking {
    use super::*;

    /// Initialize the staking program with global configuration
    /// 
    /// # Arguments
    /// * `ctx` - Context containing payer, admin, config, and reward pool accounts
    /// 
    /// # Effects
    /// - Creates ConfigAccount with admin and charity wallet addresses
    /// - Creates empty RewardPoolTokenAccount (PDA)
    /// - Sets is_initialized flag to true
    pub fn initialize_program(ctx: Context<InitializeProgram>) -> Result<()> {
        instructions::initialize_program(ctx)
    }

    /// Lock tokens for staking with automatic reward allocation
    /// 
    /// # Arguments
    /// * `ctx` - Context containing user, token accounts, and staking accounts
    /// * `amount` - Amount of tokens to lock (must be >= 1)
    /// * `lock_duration_seconds` - Duration to lock tokens (300s to 777 days)
    /// * `nonce` - Unique nonce to enable multiple locks per user
    /// 
    /// # Effects
    /// - Validates staking parameters
    /// - Calculates 27% APR reward based on lock duration
    /// - Transfers staked tokens to staking account
    /// - Transfers reward tokens from pool to reward account (signed by PDA)
    /// - Creates StakingAccount record with lock details
    /// 
    /// # Errors
    /// - InsufficientStakingAmount: amount < 1
    /// - InsufficientLockDuration: duration < 300s
    /// - ExcessiveLockDuration: duration > 777 days
    /// - InsufficientRewardPoolBalance: reward pool lacks funds
    pub fn lock_token(
        ctx: Context<LockToken>,
        amount: u64,
        lock_duration_seconds: i64,
        nonce: u64,
    ) -> Result<()> {
        instructions::lock_token(ctx, amount, lock_duration_seconds, nonce)
    }

    /// Claim rewards and withdraw staked tokens
    /// 
    /// # Arguments
    /// * `ctx` - Context containing user, staking, and token accounts
    /// 
    /// # Effects
    /// - Verifies unlock time has been reached or calculates penalty
    /// - If early withdrawal: transfers 3% penalty to charity wallet
    /// - Transfers principal + rewards to user
    /// - Closes staking token and reward accounts
    /// - Refunds rent SOL to user
    /// 
    /// # Penalty Logic
    /// - Early withdrawal: deduct 3% of initial staked amount to charity
    /// - On-time claim: full principal + full reward to user
    pub fn claim_reward(ctx: Context<ClaimReward>) -> Result<()> {
        instructions::claim_reward(ctx)
    }

    /// Refill the reward pool
    /// 
    /// # Arguments
    /// * `ctx` - Context containing admin and reward pool accounts
    /// * `amount` - Amount of tokens to transfer to reward pool
    /// 
    /// # Effects
    /// - Verifies signer is the admin wallet from ConfigAccount
    /// - Transfers tokens from admin account to reward pool account
    /// 
    /// # Errors
    /// - UnauthorizedAdmin: signer is not admin wallet
    pub fn refill_pool(ctx: Context<RefillPool>, amount: u64) -> Result<()> {
        instructions::refill_pool(ctx, amount)
    }
}

// Re-export for use in other modules
pub use state::{ConfigAccount, StakingAccount};
pub use errors::StakingError;