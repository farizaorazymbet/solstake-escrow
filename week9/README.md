# Week 9 — SolStake Escrow: депозит покупателя

Покупатель вносит токены в vault эскроу. CPI в SPL Token `transfer`.

## Задание недели
- `fund_escrow` — покупатель переводит ровно `amount` токенов в vault
- Проверки: только покупатель (`OnlyBuyer`), статус `Created`, достаточно средств
- После депозита статус → `Funded`

## CPI
```
buyer_token_account  ──transfer──► escrow_vault
      подписывает buyer
```

## Devnet
Транзакция `fund_escrow` проходит, vault получает 1 000 000 (1 токен, 6 decimals).

## Тесты
Те же 5 тестов + проверка баланса vault после депозита.
