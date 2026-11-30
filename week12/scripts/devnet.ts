import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { SolEscrow } from "../target/types/sol_escrow";
import { Keypair, PublicKey, SystemProgram } from "@solana/web3.js";
import { TOKEN_PROGRAM_ID, createMint, createAccount, mintTo, getAccount } from "@solana/spl-token";
import fs from "fs";

async function main() {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);
  const program = anchor.workspace.SolEscrow as Program<SolEscrow>;
  const wallet = provider.wallet as anchor.Wallet;

  console.log("Program:", program.programId.toBase58());
  console.log("Wallet:", wallet.publicKey.toBase58());

  // Create test token
  const mint = await createMint(provider.connection, wallet.payer, wallet.publicKey, null, 6);
  console.log("Mint:", mint.toBase58());

  const buyerAta = await createAccount(provider.connection, wallet.payer, mint, wallet.publicKey);
  await mintTo(provider.connection, wallet.payer, mint, buyerAta, wallet.payer, 10_000_000);

  const seller = Keypair.generate();
  const arbiter = Keypair.generate();
  const sellerAta = await createAccount(provider.connection, wallet.payer, mint, seller.publicKey);

  const escrowId = new anchor.BN(Date.now());
  const amount = new anchor.BN(1_000_000);
  const deadline = new anchor.BN(Math.floor(Date.now() / 1000) + 86400);

  const [escrowPda] = PublicKey.findProgramAddressSync(
    [Buffer.from("escrow"), wallet.publicKey.toBuffer(), seller.publicKey.toBuffer(), escrowId.toArrayLike(Buffer, "le", 8)],
    program.programId
  );
  const [vaultPda] = PublicKey.findProgramAddressSync(
    [Buffer.from("vault"), escrowPda.toBuffer()],
    program.programId
  );

  // Initialize
  const initTx = await program.methods
    .initializeEscrow(escrowId, amount, deadline)
    .accounts({
      buyer: wallet.publicKey, seller: seller.publicKey, arbiter: arbiter.publicKey,
      tokenMint: mint, escrow: escrowPda, vault: vaultPda,
      systemProgram: SystemProgram.programId, tokenProgram: TOKEN_PROGRAM_ID,
      rent: anchor.web3.SYSVAR_RENT_PUBKEY,
    }).rpc();
  console.log("initialize_escrow:", initTx);

  // Fund
  const fundTx = await program.methods.fundEscrow().accounts({
    buyer: wallet.publicKey, escrow: escrowPda,
    buyerTokenAccount: buyerAta, vault: vaultPda, tokenProgram: TOKEN_PROGRAM_ID,
  }).rpc();
  console.log("fund_escrow:", fundTx);

  const result = {
    mint: mint.toBase58(),
    escrow: escrowPda.toBase58(),
    vault: vaultPda.toBase58(),
    seller: seller.publicKey.toBase58(),
    arbiter: arbiter.publicKey.toBase58(),
    transactions: { initialize: initTx, fund: fundTx },
  };
  fs.writeFileSync("devnet-result.json", JSON.stringify(result, null, 2));
  console.log("Done! Results in devnet-result.json");
}

main().catch(console.error);
