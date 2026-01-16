use crate::eth::{ClientArc, connect_client, load_contract};
use ethers::types::Address;
use eyre::Result;

pub async fn run(name: String, ngo: String, pk: Option<String>) -> Result<()> {
    let client: ClientArc = connect_client(pk).await?;

    let contract = load_contract(client)?;

    let ngo_address: Address = ngo.parse()?;

    println!("Creating campaign '{}' for NGO {}", name, ngo_address);

    let call = contract.create_campaign(name, ngo_address);

    let pending_tx = call.send().await?;

    let receipt = pending_tx
        .await?
        .ok_or_else(|| eyre::eyre!("Transaction dropped from mempool"))?;

    println!("Campaign created in tx: {:?}", receipt.transaction_hash);

    Ok(())
}
