use crate::eth::{connect_client, load_contract};
use ethers::types::U256;
use ethers::utils::parse_ether;
use eyre::Result;

pub async fn run(campaign_id: u64, donating_amount: String, pk: Option<String>) -> Result<()> {
    let client = connect_client(pk).await?;
    let contract = load_contract(client)?;

    let amount_wei: U256 = parse_ether(&donating_amount)?;
    let (_id, name, _ngo, _active, _total_donated) =
        contract.campaigns(campaign_id.into()).call().await?;

    println!(
        "Donating {} ETH ({} wei) to campaign {} ({})",
        donating_amount, amount_wei, campaign_id, name,
    );

    let call = contract.donate(campaign_id.into()).value(amount_wei);

    let pending_tx = call.send().await?;
    let receipt = pending_tx
        .await?
        .ok_or_else(|| eyre::eyre!("Transaction dropped by mempool!"))?;

    println!("Donation tx mined: {}", receipt.transaction_hash);

    Ok(())
}
