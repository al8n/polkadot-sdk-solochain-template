use clap::{Parser, Subcommand};
use frame_support::crypto::ecdsa::ECDSAExt;
use sp_core::{ecdsa, keccak_256, Pair, H160};

use hex::FromHex;
use subxt::{OnlineClient, PolkadotConfig};
use subxt_signer::sr25519::{self, dev};

#[subxt::subxt(runtime_metadata_path = "../username.scale")]
pub mod polkadot {}

/// Simple CLI for username pallet
#[derive(Parser, Debug)]
#[command(name = "username-cli")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Generate an ETH address
    Generate {
        #[arg(short, long)]
        username: String,
    },
    /// Set username in chain storage
    Set {
        /// Username to set
        #[arg(short, long)]
        username: String,
        /// The ethereum address
        #[arg(short, long)]
        eth: String,
        /// The address of the node to connect to
        #[arg(short, long, default_value = "ws://127.0.0.1:9933")]
        node: String,
    },
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Generate { username } => {
            let eth = generate();

            println!("eth: 0x{}", hex::encode(eth));
            println!("username: {}", username);
        }
        Commands::Set {
            username,
            eth,
            node,
        } => {
            let api = OnlineClient::<PolkadotConfig>::from_url(&node).await?;
            let payer = dev::alice();
            let eth = parse_h160(&eth)?;
            let call = polkadot::tx()
                .template()
                .set_username(eth, username.clone().into_bytes());

            let events = api
                .tx()
                .sign_and_submit_then_watch_default(&call, &payer)
                .await?
                .wait_for_finalized_success()
                .await?;

            if let Some(ev) = events.find_first::<polkadot::template::events::Set>()? {
                let uname = String::from_utf8_lossy(ev.username.0.as_slice());
                println!(
                    "UsernameSet => account={:?}, username={}",
                    ev.account_id, uname
                );
            } else {
                println!("UsernameSet event not found in that block");
            }
        }
    }

    Ok(())
}

fn parse_h160(s: &str) -> anyhow::Result<H160> {
    let t = s.strip_prefix("0x").unwrap_or(s);
    let bytes = <[u8; 20]>::from_hex(t).map_err(|_| anyhow::anyhow!("invalid H160"))?;
    Ok(H160::from(bytes))
}

fn generate() -> H160 {
    let pair = ecdsa::Pair::generate().0;
    let pubkey = pair.public();
    H160::from(pubkey.to_eth_address().expect("to_eth_address"))
}
