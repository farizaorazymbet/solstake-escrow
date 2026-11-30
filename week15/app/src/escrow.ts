import { PublicKey, Connection } from "@solana/web3.js";
import { Program, AnchorProvider } from "@coral-xyz/anchor";
import { AnchorWallet } from "@solana/wallet-adapter-react";

export const PROGRAM_ID = new PublicKey("EscW7rXb4LTpSVzVQ8yH9kP2NmF6j3dXcRvAz4TqWnEu");

export const ESCROW_SEED = Buffer.from("escrow");
export const VAULT_SEED = Buffer.from("vault");

export function escrowPda(buyer: PublicKey, seller: PublicKey, escrowId: bigint | number): [PublicKey, number] {
  const buf = Buffer.alloc(8);
  buf.writeBigUInt64LE(BigInt(escrowId));
  return PublicKey.findProgramAddressSync(
    [ESCROW_SEED, buyer.toBuffer(), seller.toBuffer(), buf],
    PROGRAM_ID
  );
}

export function vaultPda(escrow: PublicKey): [PublicKey, number] {
  return PublicKey.findProgramAddressSync([VAULT_SEED, escrow.toBuffer()], PROGRAM_ID);
}

export function explorer(type: "tx" | "address", id: string): string {
  return `https://explorer.solana.com/${type}/${id}?cluster=devnet`;
}

export function short(addr: string): string {
  return addr.slice(0, 4) + "…" + addr.slice(-4);
}

export function fmt(n: number, d = 2): string {
  return (n / 1e6).toFixed(d);
}

export const STATUS_LABELS: Record<string, string> = {
  created: "Создан",
  funded: "Оплачен",
  delivered: "Доставлен",
  completed: "Завершён",
  disputed: "Спор",
  refunded: "Возврат",
  expired: "Истёк",
};

export function statusName(status: any): string {
  const key = Object.keys(status)[0];
  return STATUS_LABELS[key] || key;
}

export function statusKey(status: any): string {
  return Object.keys(status)[0];
}
