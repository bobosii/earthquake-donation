use crate::eth::{ClientArc, connect_client, load_contract};
use ethers::types::U256;
use ethers::utils::format_ether;
use eyre::Result;

pub async fn run(pk: Option<String>) -> Result<()> {
    let client: ClientArc = connect_client(pk).await?;
    let contract = load_contract(client)?; // EarthquakeDonation<Client>

    // Toplam kaç kampanya var? (nextCampaignId -> bir sonraki id)
    let next_id: U256 = contract.next_campaign_id().call().await?;
    let total = next_id.as_u64();

    println!("Total campaigns: {}", total);
    println!("----------------------------------------");

    for i in 0..total {
        let (id, name, ngo, active, total_donated) =
            contract.campaigns(i.into()).call().await?;

        let total_eth = format_ether(total_donated);

        println!("ID:          {}", id);
        println!("Name:        {}", name);
        println!("NGO:         {:?}", ngo);
        println!("Active:      {}", active);
        println!("TotalDonated: {} ETH", total_eth);
        println!("----------------------------------------");
    }

    Ok(())
}
