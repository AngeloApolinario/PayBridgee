# PayBridge

PayBridge is a **Soroban smart contract on Stellar** for freelance payment escrow.

It allows a client to create an invoice, deposit funds into escrow, release payment to a freelancer, or receive a refund after a deadline.

## Features

* Create freelance invoices
* Deposit payments into escrow
* Release payment to freelancers
* Refund payments after deadlines
* Prevent unauthorized invoice actions
* Track invoice status on-chain

## Invoice Flow

```text
Created
   ↓
Funded
   ↓
 ┌─────────────┐
 ↓             ↓
Released     Refunded
```

* **Created** — Invoice exists but is not funded.
* **Funded** — Client payment is held by the contract.
* **Released** — Freelancer receives payment.
* **Refunded** — Client receives the payment back after the deadline.

## Contract Functions

| Function          | Purpose                              |
| ----------------- | ------------------------------------ |
| `initialize`      | Configure the payment token          |
| `create_invoice`  | Create a new invoice                 |
| `fund_invoice`    | Deposit funds into escrow            |
| `release_invoice` | Pay the freelancer                   |
| `refund_invoice`  | Refund the client after the deadline |
| `get_invoice`     | Read invoice information             |

## Tech Stack

* Rust
* Soroban SDK `27.0.6`
* Stellar
* Stellar Asset Contract (SAC)

## Build

```bash
cargo build --release
```

## Run Tests

```bash
cargo test
```

The test suite covers:

* Successful payment flow
* Unauthorized release protection
* Invoice state verification
* Duplicate invoice prevention
* Refund after deadline

## Example

A client creates a 600-token invoice:

```text
Create invoice
      ↓
Fund 600 tokens
      ↓
PayBridge holds 600
      ↓
Client approves
      ↓
Freelancer receives 600
```

If the deadline passes before release:

```text
Fund invoice
     ↓
Deadline passes
     ↓
Client requests refund
     ↓
Client receives funds back
```

## Security Note

This project is currently a **prototype**. Before using real funds, the contract should receive a security audit, particularly around initialization, token configuration, and dispute handling.

## License

No license has been specified yet.


**Stellar Notes DApp** - Securing Your Thoughts on the Blockchain

✅ Transaction submitted successfully!
🔗 https://stellar.expert/explorer/testnet/tx/afa7f1400937858a985739b6c3f42bd672e0ddf1c6f46a515b62188b8d788f92
🔗 https://lab.stellar.org/r/testnet/contract/CBJFX62NQ2RPHF36JCE7HIPICCELSBF7EQTPFOALHEVAG44RO3YQCACV
✅ Deployed!
CBJFX62NQ2RPHF36JCE7HIPICCELSBF7EQTPFOALHEVAG44RO3YQCACV