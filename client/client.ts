import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { PublicKey, Connection } from "@solana/web3.js";
import IDL from "../target/idl/staking.json";

export interface StakingProgram {
  address: PublicKey;
}

/**
 * Initialize Staking Program Client
 * @param connection - Solana connection
 * @param wallet - Anchor wallet
 * @returns Program instance
 */
export function getStakingProgram(
  connection: Connection,
  wallet: anchor.Wallet
): Program {
  const provider = new anchor.AnchorProvider(connection, wallet, {
    commitment: "processed",
  });

  const programId = new PublicKey(IDL.address);
  const program = new Program(IDL as any, programId, provider);

  return program;
}

/**
 * Get Staking Account PDA
 * @param userPublicKey - User's public key
 * @param programId - Staking program ID
 * @returns PDA address and bump
 */
export async function getStakingAccountPDA(
  userPublicKey: PublicKey,
  programId: PublicKey
): Promise<[PublicKey, number]> {
  return await PublicKey.findProgramAddress(
    [
      Buffer.from("staking_account"),
      userPublicKey.toBuffer(),
    ],
    programId
  );
}

/**
 * Get Vault PDA for a specific token
 * @param tokenMint - Token mint address
 * @param programId - Staking program ID
 * @returns PDA address and bump
 */
export async function getVaultPDA(
  tokenMint: PublicKey,
  programId: PublicKey
): Promise<[PublicKey, number]> {
  return await PublicKey.findProgramAddress(
    [
      Buffer.from("vault"),
      tokenMint.toBuffer(),
    ],
    programId
  );
}

export default {
  getStakingProgram,
  getStakingAccountPDA,
  getVaultPDA,
};