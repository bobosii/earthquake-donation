mod commands;
mod eth;

use clap::{Parser, Subcommand};
use eyre::Result;

#[derive(Debug, Subcommand)]
enum Commands {
    /// Create a new donation campaign.
    /// In moment only owner can call.
    CreateCampaign {
        /// Campaign name (e.g. `Hatay Acil Destek`)
        name: String,
        /// NGO: Etherium address responsible for this campaign
        ngo: String,
    },
    Donate {
        /// Campaign ID
        campaign_id: u64,

        /// Amount in ETH
        #[arg(long)]
        amount: String,
    },

    /// List all campaigns
    ListCampaigns,

    /// List donations for a specific campaign
    ListDonations {
        /// Campaign ID
        campaign_id: u64,
    },
}

#[derive(Debug, Parser)]
#[command(
    name = "earthquake-cli",
    about = "CLI for the EarthquakeDonation contract on HardHat localhost"
)]
struct Cli {
    #[arg(long, global = true)]
    private_key: Option<String>,
    #[command(subcommand)]
    commands: Commands,
}

#[tokio::main]
async fn main() -> Result<()> {
    dotenvy::dotenv().ok();

    let cli = Cli::parse();

     match cli.commands {
        Commands::CreateCampaign { name, ngo } => {
            commands::create_campaign::run(name, ngo, cli.private_key.clone()).await?;
        }
        Commands::Donate { campaign_id, amount } => {
            commands::donation::run(campaign_id, amount, cli.private_key.clone()).await?;
        }
        Commands::ListCampaigns => {
            commands::list_campaigns::run(cli.private_key.clone()).await?;
        }
        Commands::ListDonations { campaign_id } => {
            commands::list_donations::run(campaign_id, cli.private_key.clone()).await?;
        }
    }

    Ok(())
}
