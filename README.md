# Raywink Launch Registry

Local Anchor prototype. No mainnet deployment. The build targets a Devnet candidate address. No production signer is included.

## Evidence

register_launch creates a single 171-byte LaunchRecord at PDA [b"launch", mint]. The current DBC pool creator signs and pays account rent. The program has no funds custody, trade instructions, record mutation, close or admin instruction.

The program checks Token-2022 ownership, observed supply of one billion tokens with nine decimals, mint and freeze authority constraints, selected extension constraints, DBC owners and discriminators, canonical pool address, pool creator, mint and configuration links, and a previous swap flag. The fixed profile checks selected configuration fields including SOL quote, 2% base fee, 201 SOL threshold, curve parameters and creator lock settings. See programs/raywink-registry/src/lib.rs for exact byte comparisons. Layout changes require review.

The record captures registration time, slot, supply and migration flag at registration. A matching pool may have been launched outside Raywink. The current creator may differ from the original creator. The creator-declared buy (0.01–10 SOL) is untrusted. Independently inspect finalized issuance and swap transactions to establish original allocations. A migration flag cannot prove LP custody or subsequent events. Metadata validation is partial. This program does not certify complete protocol compliance.

## Local verification

Run from the repository root on Linux with native Rust and Cargo (tested with rustc 1.101), Node, Python 3 and Anza platform-tools v1.59 extracted under ~/sbf with rust/bin and llvm/bin. Both Rust lockfiles are included.

```sh
python3 -m venv ~/rwsim
~/rwsim/bin/pip install solders==0.29.0
npm install --no-save --ignore-scripts @meteora-ag/dynamic-bonding-curve-sdk@2.0.0 @solana/web3.js@1
bash scripts/verify.sh
```

The script checks native tests, regenerates and compares the Anchor IDL, builds the stripped SBF binary, runs synthetic LiteSVM transactions and checks DBC SDK layouts and address derivation. Synthetic fixtures exercise the registry in isolation. They do not execute a real DBC launch. No RPC or funded key is needed for tests.

Before mainnet release replace the local program ID throughout, regenerate the IDL with the tools/idl helper, rerun tests, validate against actual DBC accounts and transactions, review upgrade authority, deployment budget and security. No automatic integration with the launch form.

## Devnet candidate

Program address FByjKR9Tz82dfdBWVmRv3zm7nJRCYq5eyAJ5mLpSe8By is reserved for testing. Deployment and successful registration are pending. Anchor defaults to local testing.

Local SBF SHA-256 is b24711572d4ab91eb1e570481d28fbf7282d28f3a36156f65d6daa446d015866. The candidate passed 58 LiteSVM tests. For independent acceptance, verify Devnet genesis, executable owner, deployed program bytes and upgrade authority. Then inspect a finalized register_launch transaction and decode its PDA with [Raywink Tools](https://github.com/elenakhripkova1185-ops/raywink-tools). A second registration must fail without changing the record.