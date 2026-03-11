//! Command-line client that sends a no-op instruction to the example Solana
//! program.

use std::{
    env,
    error::Error,
    io::{self, ErrorKind, Write as _},
    path::PathBuf,
    str::FromStr as _,
};

use hello_solana_program as _;
use solana_client::rpc_client::RpcClient;
use solana_program as _;
use solana_sdk::{
    commitment_config::CommitmentConfig,
    instruction::Instruction,
    message::Message,
    pubkey::Pubkey,
    signature::{Signer as _, read_keypair_file},
    transaction::Transaction,
};

/// Default local validator RPC endpoint.
const DEFAULT_RPC_URL: &str = "http://127.0.0.1:8899";
/// Expected invocation syntax for the example client.
const USAGE: &str =
    "Usage: cargo run --features client --bin client -- <PROGRAM_ID> [RPC_URL] [KEYPAIR_PATH]";

/// Resolves the default keypair path from the current user's home directory.
fn default_keypair_path() -> PathBuf {
    env::var_os("HOME").map_or_else(
        || PathBuf::from(".config/solana/id.json"),
        |home| PathBuf::from(home).join(".config/solana/id.json"),
    )
}

/// Parses CLI arguments into the program id, RPC URL, and signer keypair path.
///
/// # Errors
///
/// Returns an error when the argument count is invalid or the provided program
/// id cannot be parsed as a `Pubkey`.
fn parse_args() -> Result<(Pubkey, String, PathBuf), Box<dyn Error>> {
    let mut args = env::args();
    let _binary_name = args.next();

    let Some(program_id) = args.next() else {
        return Err(Box::new(io::Error::new(
            ErrorKind::InvalidInput,
            format!("missing required PROGRAM_ID argument. {USAGE}"),
        )));
    };

    let rpc_url = args.next().unwrap_or_else(|| DEFAULT_RPC_URL.to_owned());
    let keypair_path = args.next().map_or_else(default_keypair_path, PathBuf::from);

    if args.next().is_some() {
        return Err(Box::new(io::Error::new(
            ErrorKind::InvalidInput,
            format!("received too many CLI arguments. {USAGE}"),
        )));
    }

    Ok((Pubkey::from_str(&program_id)?, rpc_url, keypair_path))
}

fn main() -> Result<(), Box<dyn Error>> {
    let (program_id, rpc_url, keypair_path) = parse_args()?;

    let payer = read_keypair_file(&keypair_path).map_err(|read_error| {
        io::Error::other(format!(
            "failed to read keypair at {}: {read_error}",
            keypair_path.to_string_lossy()
        ))
    })?;
    let rpc = RpcClient::new_with_commitment(rpc_url, CommitmentConfig::confirmed());

    let ix = Instruction::new_with_bytes(program_id, &[], vec![]);
    let blockhash = rpc.get_latest_blockhash()?;
    let message = Message::new(&[ix], Some(&payer.pubkey()));
    let tx = Transaction::new(&[&payer], message, blockhash);
    let signature = rpc.send_and_confirm_transaction(&tx)?;

    writeln!(io::stdout(), "sent transaction: {signature}")?;
    Ok(())
}
