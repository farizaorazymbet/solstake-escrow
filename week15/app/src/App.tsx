import { useCallback, useState } from "react";
import { useConnection, useAnchorWallet } from "@solana/wallet-adapter-react";
import { WalletMultiButton } from "@solana/wallet-adapter-react-ui";
import { PublicKey } from "@solana/web3.js";
import { escrowPda, vaultPda, explorer, short, fmt, statusName, statusKey } from "./escrow";

type EscrowView = {
  buyer: string; seller: string; arbiter: string;
  amount: number; fundedAmount: number; status: any;
  deadline: number; escrowKey: string;
};

export default function App() {
  const { connection } = useConnection();
  const wallet = useAnchorWallet();
  const [escrow, setEscrow] = useState<EscrowView | null>(null);
  const [note, setNote] = useState<{ ok: boolean; text: string } | null>(null);
  const [lookupBuyer, setLookupBuyer] = useState("");
  const [lookupSeller, setLookupSeller] = useState("");
  const [lookupId, setLookupId] = useState("1");

  const lookup = useCallback(async () => {
    try {
      setNote(null);
      const buyer = new PublicKey(lookupBuyer);
      const seller = new PublicKey(lookupSeller);
      const [pda] = escrowPda(buyer, seller, Number(lookupId));
      const info = await connection.getAccountInfo(pda);
      if (!info) { setNote({ ok: false, text: "Эскроу не найден" }); return; }
      // Simple decode (skip 8 byte discriminator)
      const data = info.data;
      const statuses = ["created", "funded", "delivered", "completed", "disputed", "refunded", "expired"];
      const statusIdx = data[160] ?? 0;
      const statusObj = { [statuses[statusIdx] ?? "created"]: {} };
      setEscrow({
        buyer: new PublicKey(data.slice(8, 40)).toBase58(),
        seller: new PublicKey(data.slice(40, 72)).toBase58(),
        arbiter: new PublicKey(data.slice(72, 104)).toBase58(),
        amount: Number(data.readBigUInt64LE(144)),
        fundedAmount: Number(data.readBigUInt64LE(152)),
        status: statusObj,
        deadline: Number(data.readBigInt64LE(169)),
        escrowKey: pda.toBase58(),
      });
      setNote({ ok: true, text: "Загружено" });
    } catch (e: any) {
      setNote({ ok: false, text: e.message });
    }
  }, [connection, lookupBuyer, lookupSeller, lookupId]);

  return (
    <div className="app">
      <header>
        <h1>🔐 SolStake Escrow</h1>
        <p className="sub">Безопасные P2P-сделки на Solana</p>
        <WalletMultiButton />
      </header>

      <main>
        <section className="panel">
          <h2>Найти эскроу</h2>
          <div className="form-grid">
            <label>Покупатель</label>
            <input value={lookupBuyer} onChange={e => setLookupBuyer(e.target.value)} placeholder="PublicKey покупателя" />
            <label>Продавец</label>
            <input value={lookupSeller} onChange={e => setLookupSeller(e.target.value)} placeholder="PublicKey продавца" />
            <label>ID</label>
            <input value={lookupId} onChange={e => setLookupId(e.target.value)} placeholder="1" />
          </div>
          <button onClick={lookup} className="btn">Найти</button>
        </section>

        {escrow && (
          <section className="panel">
            <h2>Сделка</h2>
            <dl className="facts">
              <div><dt>Адрес</dt><dd><a href={explorer("address", escrow.escrowKey)} target="_blank" rel="noreferrer">{short(escrow.escrowKey)}</a></dd></div>
              <div><dt>Покупатель</dt><dd><a href={explorer("address", escrow.buyer)} target="_blank" rel="noreferrer">{short(escrow.buyer)}</a></dd></div>
              <div><dt>Продавец</dt><dd><a href={explorer("address", escrow.seller)} target="_blank" rel="noreferrer">{short(escrow.seller)}</a></dd></div>
              <div><dt>Арбитр</dt><dd><a href={explorer("address", escrow.arbiter)} target="_blank" rel="noreferrer">{short(escrow.arbiter)}</a></dd></div>
              <div><dt>Статус</dt><dd><strong>{statusName(escrow.status)}</strong></dd></div>
              <div><dt>Сумма</dt><dd className="num">{fmt(escrow.amount)}</dd></div>
              <div><dt>Внесено</dt><dd className="num">{fmt(escrow.fundedAmount)}</dd></div>
              <div><dt>Дедлайн</dt><dd>{new Date(escrow.deadline * 1000).toLocaleString()}</dd></div>
            </dl>
          </section>
        )}

        {!wallet && <p className="muted">Подключите кошелёк (Phantom, сеть Devnet) для управления сделками.</p>}

        <section className="panel info">
          <h2>Как это работает</h2>
          <ol>
            <li><strong>Создание:</strong> покупатель создаёт эскроу с адресом продавца, арбитра, суммой и дедлайном</li>
            <li><strong>Оплата:</strong> покупатель вносит токены в vault контракта</li>
            <li><strong>Доставка:</strong> продавец подтверждает выполнение</li>
            <li><strong>Получение:</strong> покупатель освобождает средства (−1% комиссия)</li>
            <li><strong>Спор:</strong> если что-то не так — покупатель открывает спор, арбитр решает</li>
            <li><strong>Защита:</strong> если дедлайн истёк — автовозврат покупателю</li>
          </ol>
        </section>
      </main>

      {note && (
        <div className={`toast ${note.ok ? "ok" : "err"}`}>
          {note.text}
          <button className="x" onClick={() => setNote(null)}>×</button>
        </div>
      )}
    </div>
  );
}
