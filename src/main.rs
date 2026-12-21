mod avail_api;
mod epoch_blocks;
mod secondary_authors;
mod traverse_chain;
pub mod utils;

use log::info;
use std::net::SocketAddr;
use structopt::StructOpt;
use utils::{Command, Opts};
use warp::Filter;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize logging (controlled by RUST_LOG) — without this, all info!/warn!/error!
    // output is silently dropped, leaving the k8s pod with no observable logs.
    env_logger::init();

    let opts = Opts::from_args();

    // Health check endpoint
    let health_route = warp::path!("health").map(|| warp::reply::json(&"OK"));

    // Start the health check server
    let mut health_port = opts.health_port;
    let mut addr: SocketAddr = ([0, 0, 0, 0], health_port).into();

    loop {
        match warp::serve(health_route.clone()).try_bind_ephemeral(addr) {
            Ok((_, server)) => {
                info!("Health check server running on port {}", health_port);
                tokio::spawn(server);
                break;
            }
            Err(_) => {
                health_port += 1;
                addr = ([0, 0, 0, 0], health_port).into();
            }
        }
    }

    match opts.command {
        Command::Traverse {
            start_block,
            end_block,
        } => {
            traverse_chain::traverse(start_block, end_block).await?;
        }
        Command::EpochBlocks { epochs } => {
            epoch_blocks::fetch_blocks_in_epochs(epochs).await?;
        }
        Command::SecondaryAuthors { block_id } => {
            secondary_authors::find_secondary_authors(block_id).await?;
        }
        Command::ChainMonitor => {
            epoch_blocks::monitor_chain().await?;
        }
    }

    Ok(())
}
