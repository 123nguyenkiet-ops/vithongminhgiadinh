# Family Smart Wallet (Soroban Smart Contract)

A non-custodial Smart Account / Account Abstraction wallet designed for family expense management built on the **Stellar Soroban** network using **Rust**.

## Features

* **Daily Spending Limits (Allowance):** Guardians (Parents) can set customized daily allowance limits for specific family members (Children).
* **Automatic 24h Reset:** The accumulated spent amount automatically resets after 24 hours from the first transaction in that cycle.
* **Fee Abstraction (Paymaster Support):** Enables meta-transactions where a third-party (Relayer) pays the network fees in XLM, while the wallet reimburses the relayer seamlessly using standard tokens (e.g., USDC).

---

## Contract Deployment Details

* **Network:** Stellar Testnet
* **Contract ID:** `CBPWC7HFENRHZEPX3OLM3BN4FBMQZC2QUXASCME4TXA5C6DL2M7DNM4M`

To inspect the deployed contract's interface and WASM bytecode structure, execute the following command in your terminal:

```bash
stellar contract inspect \
  --id CBPWC7HFENRHZEPX3OLM3BN4FBMQZC2QUXASCME4TXA5C6DL2M7DNM4M \
  --network testnet

<img width="1366" height="768" alt="image" src="https://github.com/user-attachments/assets/817b0d8d-24a2-4e3d-9ada-64f28358b247" />
