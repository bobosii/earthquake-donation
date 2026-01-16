use crate::eth::{connect_client, load_contract, format_time_stamp};
use ethers::utils::format_ether;
use eyre::Result;

pub async fn run(campaign_id: u64, pk: Option<String>) -> Result<()> {
    let client = connect_client(pk).await?;

    let contract = load_contract(client)?;

    let count = contract
        .get_donation_count(campaign_id.into())
        .call()
        .await?;


    let (_id, name, _ngo, _active, _total_donated) =
        contract.campaigns(campaign_id.into()).call().await?;

    let n = count.as_u64();
    println!("Donations for campaign ({}) {}: {}",name, campaign_id, n);
    println!("----------------------------------------");

    for index in 0..n {
        let (donor, amount, timestamp) = contract
            .get_donation(campaign_id.into(), index.into())
            .call()
            .await?;

        let amount_eth = format_ether(amount);

        println!("Index:    {}", index);
        println!("Donor:    {:?}", donor);
        println!("Amount:   {} ETH", amount_eth);
        println!("Timestamp: {}", format_time_stamp(timestamp));
        println!("----------------------------------------");
    }

    Ok(())
}
