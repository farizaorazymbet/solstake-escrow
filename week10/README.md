# Week 10 — SolStake Escrow: подтверждение и вывод

Продавец подтверждает доставку, покупатель освобождает средства.

## Задание недели
- `confirm_delivery` — продавец меняет статус на `Delivered`
- `release_funds` — покупатель подтверждает получение, средства переводятся продавцу
- Комиссия платформы 1% вычитается при выводе
- PDA vault подписывает перевод через `invoke_signed`

## Вывод средств
```
escrow_vault ──transfer──► seller_token_account  (99%)
             ──transfer──► platform_fee_account  (1%)
      подписывает PDA escrow через seeds
```

## Devnet
| | |
|---|---|
| `confirm_delivery` | tx в devnet |
| `release_funds` | tx в devnet |

Продавец получил 990 000, платформа 10 000 (1%).

## Тесты
Проверка: баланс продавца = 990 000, баланс платформы = 10 000.
