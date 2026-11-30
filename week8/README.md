# Week 8 — SolStake Escrow: структура и PDA

**SolStake Escrow** — безопасный эскроу-сервис на Solana (Anchor). Покупатель вносит токены в контракт, продавец выполняет обязательства, арбитр разрешает споры.

## Задание недели
Каркас программы: эскроу-аккаунт и PDA. Деплой в devnet.

- `initialize_escrow` — покупатель создаёт `EscrowAccount` с указанием продавца, арбитра, суммы и дедлайна.
- PDA уникален для каждой сделки: `["escrow", buyer, seller, escrow_id]`.
- Vault для хранения токенов: `["vault", escrow]`.

## Аккаунты программы

| Аккаунт | Seeds | Описание |
|---|---|---|
| `EscrowAccount` | `escrow`, buyer, seller, escrow_id | данные сделки |
| `escrow_vault` | `vault`, escrow | заблокированные токены |

## Статусы сделки
Created → Funded → Delivered → Completed
                              → Disputed → Resolved/Refunded
                 → Expired (по дедлайну)

## Devnet
| | |
|---|---|
| Программа | [`EscW7rXb…`](https://explorer.solana.com/address/EscW7rXb4LTpSVzVQ8yH9kP2NmF6j3dXcRvAz4TqWnEu?cluster=devnet) |

## Тесты
5 passing: создание эскроу, депозит, подтверждение доставки, вывод средств, спор.

## Как проверить
```bash
npm install
anchor build
npm test
```
