// SPDX-License-Identifier: MIT
pragma solidity ^0.8.20;

/// @title EarthquakeDonation - Deprem bağışlarını takip eden kontrat
contract EarthquakeDonation {
    address public owner;
    uint256 public nextCampaignId;

    struct Campaign {
        uint256 id;
        string name;
        string description;
        address ngo;
        bool active;
        uint256 open;
        uint256 close;
        uint256 totalDonated;
    }

    struct Donation {
        address donor;
        uint256 amount;
        uint256 timestamp;
    }

    // campaignId => kampanya bilgisi
    mapping(uint256 => Campaign) public campaigns;

    // campaignId => o kampanyaya yapılan bağış listesi
    mapping(uint256 => Donation[]) private campaignDonations;

    event CampaignCreated(uint256 indexed id, string name, address indexed ngo);
    event CampaignStatusChanged(uint256 indexed id, bool active);
    event Donated(
        uint256 indexed campaignId, address indexed donor, uint256 amount
    );

    modifier onlyOwner() {
        require(msg.sender == owner, "Only owner");
        _;
    }

    modifier campaignExists(uint256 campaignId) {
        require(
            campaigns[campaignId].id == campaignId, "Campaign does not exist"
        );
        _;
    }

    constructor() {
        owner = msg.sender;
    }

    /// @notice Yeni bir bagis kampanyasi olusturur
    /// @param name Kampanya adi (örn. "Hatay Deprem Acil Destek")
    /// @param ngo Kampanyadan sorumlu kurumun adresi
    function createCampaign(
        string memory name,
        address ngo,
        string description,
        uint256 open,
        uint256 close
    ) external onlyOwner returns (uint256) {
        require(bytes(name).length > 0, "Name required");
        require(ngo != address(0), "NGO address required");

        uint256 campaignId = nextCampaignId;
        campaigns[campaignId] = Campaign({
            id: campaignId,
            name: name,
            ngo: ngo,
            active: true,
            description: description,
            open: open,
            close: close,
            totalDonated: 0
        });

        nextCampaignId++;

        emit CampaignCreated(campaignId, name, ngo);
        return campaignId;
    }

    /// @notice Kampanyayi aktif/pasif hale getirir
    function setCampaignActive(uint256 campaignId, bool isActive)
        external
        onlyOwner
        campaignExists(campaignId)
    {
        campaigns[campaignId].active = isActive;
        emit CampaignStatusChanged(campaignId, isActive);
    }

    /// @notice Bir kampanyaya bagis yap
    /// @dev msg.value bagis miktaridir
    function donate(uint256 campaignId)
        external
        payable
        campaignExists(campaignId)
    {
        require(campaigns[campaignId].active, "Campaign not active");
        require(msg.value > 0, "Donation must be > 0");

        campaigns[campaignId].totalDonated += msg.value;

        campaignDonations[campaignId].push(
            Donation({
                donor: msg.sender,
                amount: msg.value,
                timestamp: block.timestamp
            })
        );

        emit Donated(campaignId, msg.sender, msg.value);
    }

    /// @notice Bir kampanyaya yapilan bagis sayisini dondurur
    function getDonationCount(uint256 campaignId)
        external
        view
        campaignExists(campaignId)
        returns (uint256)
    {
        return campaignDonations[campaignId].length;
    }

    /// @notice Belirli bir bagisi detaylariyla dondurur
    function getDonation(uint256 campaignId, uint256 index)
        external
        view
        campaignExists(campaignId)
        returns (address donor, uint256 amount, uint256 timestamp)
    {
        require(
            index < campaignDonations[campaignId].length, "Index out of bounds"
        );
        Donation memory d = campaignDonations[campaignId][index];
        return (d.donor, d.amount, d.timestamp);
    }
}
