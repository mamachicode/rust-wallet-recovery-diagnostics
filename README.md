# Rust Wallet Recovery Diagnostics

Small Rust CLI for validating Bitcoin/Ethereum addresses and BIP44 derivation paths.

## Verification

- 6 tests passing
- cargo clippy -- -D warnings

## Safety

Public addresses and derivation-path metadata only. No seed phrases, private keys, passwords, or credential recovery.
