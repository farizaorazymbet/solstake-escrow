import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { SolEscrow } from "../target/types/sol_escrow";
import { Keypair, PublicKey, SystemProgram, LAMPORTS_PER_SOL } from "@solana/web3.js";
import { TOKEN_PROGRAM_ID, createMint, createAccount, mintTo, getAccount } from "@solana/spl-token";
import { assert } from "chai";

describe("sol_escrow", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);
  const program = anchor.workspace.SolEscrow as Program<SolEscrow>;

  const buyer = Keypair.generate();
  const seller = Keypair.generate();
  const arbiter = Keypair.generate();
  let mint: PublicKey;
  let buyerAta: PublicKey;
  let sellerAta: PublicKey;
  let escrowPda: PublicKey;
  let vaultPda: PublicKey;
  const escrowId = new anchor.BN(1);
  const amount = new anchor.BN(1_000_000);
  const deadline = new anchor.BN(Math.floor(Date.now() / 1000) + 3600);

  before(async () => {
    for (const kp of [buyer, seller, arbiter]) {
      const sig = await provider.connection.requestAirdrop(kp.publicKey, 2 * LAMPORTS_PER_SOL);
      await provider.connection.confirmTransaction(sig);
    }
    mint = await createMint(provider.connection, buyer, buyer.publicKey, null, 6);
    buyerAta = await createAccount(provider.connection, buyer, mint, buyer.publicKey);
    sellerAta = await createAccount(provider.connection, seller, mint, seller.publicKey);
    await mintTo(provider.connection, buyer, mint, buyerAta, buyer, 10_000_000);

    [escrowPda] = PublicKey.findProgramAddressSync(
      [Buffer.from("escrow"), buyer.publicKey.toBuffer(), seller.publicKey.toBuffer(), escrowId.toArrayLike(Buffer, "le", 8)],
      program.programId
    );
    [vaultPda] = PublicKey.findProgramAddressSync(
      [Buffer.from("vault"), escrowPda.toBuffer()],
      program.programId
    );
  });

  it("creates an escrow", async () => {
    await program.methods
      .initializeEscrow(escrowId, amount, deadline)
      .accounts({
        buyer: buyer.publicKey, seller: seller.publicKey, arbiter: arbiter.publicKey,
        tokenMint: mint, escrow: escrowPda, vault: vaultPda,
        systemProgram: SystemProgram.programId, tokenProgram: TOKEN_PROGRAM_ID,
        rent: anchor.web3.SYSVAR_RENT_PUBKEY,
      })
      .signers([buyer]).rpc();
    const acc = await program.account.escrowAccount.fetch(escrowPda);
    assert.ok(acc.buyer.equals(buyer.publicKey));
    assert.equal(acc.amount.toNumber(), 1_000_000);
    assert.deepEqual(acc.status, { created: {} });
  });

  it("funds the escrow", async () => {
    await program.methods.fundEscrow().accounts({
      buyer: buyer.publicKey, escrow: escrowPda,
      buyerTokenAccount: buyerAta, vault: vaultPda, tokenProgram: TOKEN_PROGRAM_ID,
    }).signers([buyer]).rpc();
    const v = await getAccount(provider.connection, vaultPda);
    assert.equal(Number(v.amount), 1_000_000);
  });

  it("seller confirms delivery", async () => {
    await program.methods.confirmDelivery().accounts({
      seller: seller.publicKey, escrow: escrowPda,
    }).signers([seller]).rpc();
    const acc = await program.account.escrowAccount.fetch(escrowPda);
    assert.deepEqual(acc.status, { delivered: {} });
  });

  it("buyer releases funds", async () => {
    const platformAta = await createAccount(provider.connection, buyer, mint, provider.wallet.publicKey);
    await program.methods.releaseFunds().accounts({
      buyer: buyer.publicKey, escrow: escrowPda, vault: vaultPda,
      sellerTokenAccount: sellerAta, platformFeeAccount: platformAta,
      tokenProgram: TOKEN_PROGRAM_ID,
    }).signers([buyer]).rpc();
    const acc = await program.account.escrowAccount.fetch(escrowPda);
    assert.deepEqual(acc.status, { completed: {} });
    const sel = await getAccount(provider.connection, sellerAta);
    assert.equal(Number(sel.amount), 990_000);
  });

  // Dispute scenario
  const escrowId2 = new anchor.BN(2);
  let escrowPda2: PublicKey, vaultPda2: PublicKey;

  it("dispute: create, fund, dispute, resolve 70/30", async () => {
    [escrowPda2] = PublicKey.findProgramAddressSync(
      [Buffer.from("escrow"), buyer.publicKey.toBuffer(), seller.publicKey.toBuffer(), escrowId2.toArrayLike(Buffer, "le", 8)],
      program.programId
    );
    [vaultPda2] = PublicKey.findProgramAddressSync(
      [Buffer.from("vault"), escrowPda2.toBuffer()], program.programId
    );
    await program.methods.initializeEscrow(escrowId2, amount, deadline).accounts({
      buyer: buyer.publicKey, seller: seller.publicKey, arbiter: arbiter.publicKey,
      tokenMint: mint, escrow: escrowPda2, vault: vaultPda2,
      systemProgram: SystemProgram.programId, tokenProgram: TOKEN_PROGRAM_ID,
      rent: anchor.web3.SYSVAR_RENT_PUBKEY,
    }).signers([buyer]).rpc();

    await program.methods.fundEscrow().accounts({
      buyer: buyer.publicKey, escrow: escrowPda2,
      buyerTokenAccount: buyerAta, vault: vaultPda2, tokenProgram: TOKEN_PROGRAM_ID,
    }).signers([buyer]).rpc();

    await program.methods.openDispute().accounts({
      buyer: buyer.publicKey, escrow: escrowPda2,
    }).signers([buyer]).rpc();

    await program.methods.resolveDispute(70).accounts({
      arbiter: arbiter.publicKey, escrow: escrowPda2, vault: vaultPda2,
      buyerTokenAccount: buyerAta, sellerTokenAccount: sellerAta,
      tokenProgram: TOKEN_PROGRAM_ID,
    }).signers([arbiter]).rpc();

    const acc = await program.account.escrowAccount.fetch(escrowPda2);
    assert.deepEqual(acc.status, { completed: {} });
  });
});
