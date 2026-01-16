use chrono::{DateTime, Utc};
use ethers::contract::abigen;
use ethers::prelude::*;
use eyre::Result;
use std::{sync::Arc, time::Duration};

abigen!(
    EarthquakeDonation,
    r#"[
        function owner() view returns (address)
        function nextCampaignId() view returns (uint256)
        function createCampaign(string name, address ngo) external returns (uint256)
        function donate(uint256 campaignId) external payable
        function campaigns(uint256) view returns (uint256, string, address, bool, uint256)
        function getDonationCount(uint256 campaignId) view returns (uint256)
        function getDonation(uint256 campaignId, uint256 index) view returns (address, uint256, uint256)
    ]"#
);

pub type Client = SignerMiddleware<Provider<Http>, LocalWallet>;
pub type ClientArc = Arc<Client>;

pub async fn connect_client_with_pk(primary_key: &str) -> Result<ClientArc> {
    let rpc_url =
        std::env::var("ETH_RPC_URL").unwrap_or_else(|_| "http://127.0.0.1:8545".to_string());

    let provider =
        Provider::<Http>::try_from(rpc_url.as_str())?.interval(Duration::from_millis(10));

    let chain_id = provider.get_chainid().await?.as_u64();
    let wallet: LocalWallet = primary_key.parse::<LocalWallet>()?.with_chain_id(chain_id);

    let client = SignerMiddleware::new(provider, wallet);

    Ok(Arc::new(client))
}

/// HardHat localhost node'a signer uzerinden baglan
pub async fn connect_client(pk_ok: Option<String>) -> Result<ClientArc> {
    let private_key = match pk_ok {
        Some(pk) => pk,
        None => std::env::var("PRIVATE_KEY")
            .expect("Either --private-key must be provided or PRIVATE_KEY env must be set"),
    };
    connect_client_with_pk(&private_key).await
}

pub fn load_contract(client: ClientArc) -> Result<EarthquakeDonation<Client>> {
    let address_str = std::env::var("CONTRACT_ADDRESS")
        .expect("Set CONTRACT_ADDRESS env var with deployed contract address");

    let address: Address = address_str.parse()?;

    Ok(EarthquakeDonation::new(address, client))
}

pub fn format_time_stamp(ts: U256) -> String {
    let secs = ts.as_u64() as i64;

    match DateTime::<Utc>::from_timestamp(secs, 0) {
        Some(dt) => dt.format("%Y-%m-%d %H:%M:%S UTC").to_string(),
        None => format!("Invalid timestamp({})",secs),
    }
}
