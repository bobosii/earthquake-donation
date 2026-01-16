# Earthquake Donation (Blockchain + CLI)

A blockchain-based donation/campaign system for earthquake relief, including:
- Solidity smart contracts + Hardhat tooling for development, testing, and deployment
- A Rust-based command-line interface (CLI) under `earthquake-cli/` to interact with the contracts

---

## Table of Contents
- [Overview](#overview)
- [Features](#features)
  - [Smart Contracts (Solidity)](#smart-contracts-solidity)
  - [CLI (Rust)](#cli-rust)
- [Repository Structure](#repository-structure)
- [Prerequisites](#prerequisites)
  - [Blockchain side](#blockchain-side)
  - [CLI side](#cli-side)
- [Quick Start](#quick-start)
- [Smart Contract Development](#smart-contract-development)
  - [Compile](#compile)
  - [Test](#test)
  - [Local Deploy](#local-deploy)
  - [Testnet Deploy](#testnet-deploy)
- [CLI (earthquake-cli)](#cli-earthquake-cli)
  - [Build](#build)
  - [Configuration (.env)](#configuration-env)
  - [Usage](#usage)
- [Environment & Secrets](#environment--secrets)
- [Git Hygiene (.gitignore)](#git-hygiene-gitignore)
- [Common Issues](#common-issues)
- [License](#license)

---

## Overview

This project provides an on-chain workflow for:
- Creating donation campaigns
- Receiving donations for campaigns
- Listing/viewing campaigns and donations

It also includes a Rust CLI that aims to make these actions easy to execute from the terminal.

---

## Features

### Smart Contracts (Solidity)
- Campaign creation (with target/goal and optional closure mechanism depending on implementation)
- Donation execution
- Read functions to list campaigns and donations
- Tests and deployment scripts/modules (Hardhat + optionally Ignition)

### CLI (Rust)
Implemented under `earthquake-cli/` with command modules such as:
- `create_campaign`
- `donation`
- `list_campaigns`
- `list_donations`

The CLI is intended to:
- Create campaigns from the terminal
- Donate to a campaign
- List campaigns and donations
- Show details (if implemented in your command set)

---

## Repository Structure

Typical layout:
- `contracts/` — Solidity contracts (e.g., `EarthquakeDonation.sol`)
- `scripts/` — deployment / transaction scripts
- `test/` — TypeScript tests
- `hardhat.config.ts` — Hardhat configuration
- `ignition/modules/` — Hardhat Ignition modules (if used)
- `earthquake-cli/` — Rust CLI project (Cargo project)

---

## Prerequisites

### Blockchain side
- Node.js (LTS recommended)
- npm (or pnpm/yarn)
- Hardhat toolchain (installed via dependencies)

### CLI side
- Rust toolchain (stable)
  - `rustc`, `cargo`

---

## Quick Start

### 1) Clone & install dependencies
```bash
git clone https://github.com/bobosii/earthquake-donation.git
cd earthquake-donation
npm install
