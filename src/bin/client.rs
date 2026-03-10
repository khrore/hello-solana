use std::{error::Error, path::PathBuf, str::FromStr};

use solana_client::rpc_client::RpcClient;
use solana_sdk::{
    commitment_config::CommitmentConfig,
    instruction::Instruction,
    message::Message,
    pubkey::Pubkey,
    signature::{Signer, read_keypair_file},
    transaction::Transaction,
};

const DEFAULT_RPC_URL: &str = "http://127.0.0.1:8899";

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 || args.len() > 4 {
        eprintln!("Usage: cargo run --bin client -- <PROGRAM_ID> [RPC_URL] [KEYPAIR_PATH]");
        std::process::exit(1);
    }

    let program_id = Pubkey::from_str(&args[1])?;
    let rpc_url = args.get(2).map_or(DEFAULT_RPC_URL, String::as_str);
    let keypair_path = args.get(3).map(PathBuf::from).unwrap_or_else(|| {
        let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
        PathBuf::from(home).join(".config/solana/id.json")
    });

    let payer = read_keypair_file(&keypair_path).map_err(|e| {
        format!(
            "failed to read keypair at {}: {e}",
            keypair_path.to_string_lossy()
        )
    })?;
    let rpc = RpcClient::new_with_commitment(rpc_url.to_string(), CommitmentConfig::confirmed());

    let ix = Instruction::new_with_bytes(program_id, &[], vec![]);
    let blockhash = rpc.get_latest_blockhash()?;
    let message = Message::new(&[ix], Some(&payer.pubkey()));
    let tx = Transaction::new(&[&payer], message, blockhash);
    let signature = rpc.send_and_confirm_transaction(&tx)?;

    println!("sent transaction: {signature}");
    Ok(())
}
