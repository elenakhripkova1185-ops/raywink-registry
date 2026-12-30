# Raywink Launch Registry

## Self-managed Devnet evidence

[Program](https://explorer.solana.com/address/FByjKR9Tz82dfdBWVmRv3zm7nJRCYq5eyAJ5mLpSe8By?cluster=devnet) · [Deployment](https://explorer.solana.com/tx/2hmo6SDu2bj7ypYoU9b2V6was9R8kj98VtPaStCEciVQfacpa9K4mKmnMKT5izdhZnKM6cFqTz8WarUf6h68SS3X?cluster=devnet) · [Registration](https://explorer.solana.com/tx/5KbBCxucJb4NdvXAq3z3FRbepyAVZ4pF6UxvYpAbeVegMwPDwdfqBefzJNPVPe6aKiL7867vGvJQ9VcMYRLxCfAc?cluster=devnet) · [Record](https://explorer.solana.com/address/Hy7c8uc46wXPdUXfoAMWGoJDvfdae8vMZHr4TSr47B7z?cluster=devnet) · [Snapshot](devnet.json)

The project Devnet signer deployed the program at slot 538360250 and held upgrade authority at verification. Finalized executable and ProgramData ownership, program linkage and ELF bytes were checked. SHA-256: `021e96ad17326e4f183d46cd7ee8df424d3ccd672939319f4e944f4c28dc8096`.

The same Devnet DBC fixture used in the earlier 0tx experiment was registered under the new program at slot 538360281. The SDK decoded the 171-byte record. Duplicate registration failed in simulation and the record remained unchanged. The declared buy does not prove execution. This is a second registration of one test mint. Mainnet issuance is unchanged.

Experimental Anchor program. No mainnet deployment. The build targets a Devnet address. No production signer is included.

## Evidence

register_launch creates a single 171-byte LaunchRecord at PDA [b"launch", mint]. The current DBC pool creator signs and pays account rent. The program has no funds custody, trade instructions, record mutation, close or admin instruction.

The program checks Token-2022 ownership, observed supply of one billion tokens with nine decimals, mint and freeze authority constraints, selected extension constraints, DBC owners and discriminators, canonical pool address, pool creator, mint and configuration links, and a previous swap flag. The fixed profile checks selected configuration fields including SOL quote, 2% base fee, 201 SOL threshold, curve parameters and creator lock settings. See programs/raywink-registry/src/lib.rs for exact byte comparisons. Layout changes require review.

The record captures registration time, slot, supply and migration flag at registration. A matching pool may have been launched outside Raywink. The current creator may differ from the original creator. The creator-declared buy (0.01–10 SOL) is untrusted. Independently inspect finalized issuance and swap transactions to establish original allocations. A migration flag cannot prove LP custody or subsequent events. Metadata validation is partial. This program does not certify complete protocol compliance.

## Local verification

Run from the repository root on Linux with native Rust and Cargo (tested with rustc 1.101), Node, Python 3 and Anza platform-tools v1.59 extracted under ~/sbf with rust/bin and llvm/bin. Both Rust lockfiles are included. For byte equality use an isolated Linux builder with CARGO_HOME set to /home/builder/.cargo before running the script. Rust embeds absolute dependency paths in panic locations. An otherwise equivalent build in a different directory can fail the digest check. Do not change the expected digest.

```sh
python3 -m venv ~/rwsim
~/rwsim/bin/pip install solders==0.29.0
npm install --no-save --ignore-scripts @meteora-ag/dynamic-bonding-curve-sdk@2.0.0 @solana/web3.js@1.99.0
bash scripts/verify.sh
```

The script checks native tests, regenerates and compares the Anchor IDL, builds the stripped SBF binary, runs synthetic LiteSVM transactions and checks DBC SDK layouts and address derivation. Synthetic fixtures exercise the registry in isolation. They do not execute a real DBC launch. No RPC or funded key is needed for tests.

Before mainnet release replace the local program ID throughout, regenerate the IDL with the tools/idl helper, rerun tests, validate against actual DBC accounts and transactions, review upgrade authority, deployment budget and security. No automatic integration with the launch form.

## Devnet program

Program address FByjKR9Tz82dfdBWVmRv3zm7nJRCYq5eyAJ5mLpSe8By is deployed on Devnet. Anchor defaults to local testing.

Local SBF (sbpfv3-solana-solana, 184176 bytes) SHA-256 is 021e96ad17326e4f183d46cd7ee8df424d3ccd672939319f4e944f4c28dc8096. The candidate passed 58 LiteSVM tests. For independent acceptance, verify Devnet genesis, executable owner, deployed program bytes and upgrade authority. Then inspect a finalized register_launch transaction and decode its PDA with [Raywink Tools](https://github.com/elenakhripkova1185-ops/raywink-tools). A second registration must fail without changing the record.

## Temporary Devnet test · 2026-12-28

A temporary 0tx Draft program on Solana Devnet registered a Meteora DBC fixture at slot 538038461. 0tx held upgrade authority for this time-limited deployment. The program bytes matched the local build during testing. The SDK decoded the finalized record. A repeat submission failed in simulation and the record remained unchanged.

- [Deployment](https://explorer.solana.com/tx/3XAkvoCembtyGfKcpWWxkuWTsP256RSebzBPm7scG4CxgML6L5VF4kfpxMyMS3AJ1jjgJG1X1amYQaXawUCPko4c?cluster=devnet)
- [Configuration](https://explorer.solana.com/tx/4NdkKec15LZYp3SHt2TgauVSwZx1B9MwtYzi2MfVro9MXSWmzmh8kKFADH5B31Lq6VS4gewNmYedJ9cw8pzqT6VF?cluster=devnet)
- [Pool and first buy](https://explorer.solana.com/tx/2fwvTuXyYQF7W1zSxAsDNcCGnhwtEwMKMNY6mZCRsihHA9fjQC8YStJX2tsx6xZYGTLHTHGRNbMkhzZAgJqYYPVB?cluster=devnet)
- [Registration](https://explorer.solana.com/tx/34LfNnSRqqy7jas4RfmKLMptY41yru3qKi8umBpBWpexu1aFymPbjNgEDQXEkn95ugNwbARNdmSVyMpV25PkCZXQ?cluster=devnet)

The test used the public Registry source at commit 003318e with the temporary address HUa2RfrWEGs9Pm2nzTsSjopByjk9iq81qCxDLgD2SSp7 substituted in the program, Anchor configuration, IDL and simulator. The verification script targeted sbpfv3-solana-solana. Stripped ELF SHA-256 was 24c494320defe61741eb0e2ca1e082414d373560d581809220f0be2d845a1e8c.

- Mint EBVhNp4Nt4XEUgc8KgPNuHW7WXJXnmcWHrc53RcisXsB
- Record 3EUswNdG5cwWkN4iTyPRZVedR6wBCXfDxwQ6D2R9tZuv
- Declared buy 10,000,000 lamports

Use the temporary ID for these historical addresses. The lease may expire and Devnet data may be pruned. No mainnet, migration or adoption claims follow from this test.

## Launch Passport

[Inspect the archived Devnet example](https://raywink.fun/passport) or [reproduce the record checks offline](https://github.com/elenakhripkova1185-ops/raywink-tools#launch-passport). The mainnet directory uses launch records without Registry instructions. The temporary account is historical evidence only.

## Verification boundaries

[Protocol](https://raywink.fun/protocol) · [Security assumptions](https://raywink.fun/security) · [Whitepaper v1.3](https://raywink.fun/whitepaper)

Native Rust tests and IDL comparison cover the source interface. The layout test checks selected DBC fields against SDK 2.0.0. Use the full local verification procedure above for SBF and simulator evidence. None of those tests establish a live deployment or an independent audit.

Source release v0.2.0-devnet · [Apache-2.0](LICENSE) · [Security](SECURITY.md) · [Contributing](CONTRIBUTING.md) · [Changes](CHANGELOG.md)

## Developer evidence

The workflow runs native Rust tests, checks the generated IDL and verifies SDK account layouts. It also builds SBF, compares the exact 184176-byte Devnet image digest and executes LiteSVM. See the pinned tool download and checksum in the workflow. Download raywink_registry.so, devnet.json and SHA256SUMS from the release into one directory and run `sha256sum -c SHA256SUMS`. Compare the ELF digest separately to finalized ProgramData using the [public inspector](https://raywink.fun/developers). The release updates verification and packaging only. Program source matches b359762201d6efad8c77f07cbade6c5cca954865. The crate version and IDL remain unchanged. No CI job deploys a program.

[Developer guide](https://raywink.fun/developers) · [Public check history](https://github.com/elenakhripkova1185-ops/raywink-registry/actions/workflows/public-checks.yml)

## Check the self-managed program

[Evidence JSON](https://raywink.fun/api/evidence) reports a finalized Solana Devnet read of the self-managed program and linked upgradeable loader data account. Compare the program address, program data and upgrade authority with Explorer on Devnet. Unknown is inconclusive. Rebuild and compare the published SHA-256 with the observed bytes. The repository main branch, tagged release and deployed program are separate objects. [Maintainers and reporting](https://raywink.fun/project#contact).

## Independent Devnet observation
Run node verify-observation.cjs after installing the workflow dependencies. Add --live to fetch finalized Devnet data again. The offline capture contains public account and transaction fields only. This read-only companion binds the pinned registration bytes to the direct DBC creation, signed swap input and receiver net change, then compares the registration and later DBC migration flags. It trusts RPC results, does not verify a destination LP position and changes no deployed program. Missing history or a failed check cannot prove a purchase.
