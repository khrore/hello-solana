# hello_solana_program

Minimal Solana workspace with:

- an on-chain program that logs `Hello, Solana!`
- a small CLI client that submits an instruction to the deployed program

## Commands

Run the default quality checks:

```bash
cargo fmt
cargo clippy --all-targets --locked -- -D warnings
```

Send a transaction with the example client:

```bash
cargo run --bin client -- <PROGRAM_ID> [RPC_URL] [KEYPAIR_PATH]
```
