import { network } from "hardhat";

async function main() {
    const { ethers } = await network.connect({
        network: "localhost",
        chainType: "l1",
    });

    const [deployer] = await ethers.getSigners();
    console.log("Deploying from: ", deployer.address);

    const Factory = await ethers.getContractFactory("EarthquakeDonation");
    const contract = await Factory.deploy();

    contract.waitForDeployment;
    console.log("Contract deployed at: ", await contract.getAddress());
}

main().catch((err) => {
    console.error(err);
    process.exitCode = 1;
})
