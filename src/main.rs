use alloy_primitives::Address as EthereumAddress;
use bitcoin::Address as BitcoinAddress;
use bitcoin::address::NetworkUnchecked;
use std::env;
use std::str::FromStr;

#[derive(Debug, PartialEq)]
enum Chain {
    Ethereum,
    Bitcoin,
    Unknown,
}

#[derive(Debug, PartialEq)]
struct DerivationInfo {
    purpose: u32,
    coin_type: u32,
    account: u32,
    change: u32,
    address_index: u32,
    likely_chain: Chain,
}

fn detect_chain(input: &str) -> Chain {
    if EthereumAddress::from_str(input).is_ok() {
        return Chain::Ethereum;
    }

    if input.parse::<BitcoinAddress<NetworkUnchecked>>().is_ok() {
        return Chain::Bitcoin;
    }

    Chain::Unknown
}

fn parse_component(component: &str) -> Option<(u32, bool)> {
    let hardened =
        component.ends_with('\'') || component.ends_with('h') || component.ends_with('H');

    let number = if hardened {
        &component[..component.len().checked_sub(1)?]
    } else {
        component
    };

    if number.is_empty() {
        return None;
    }

    Some((number.parse::<u32>().ok()?, hardened))
}

fn analyze_bip44_path(input: &str) -> Option<DerivationInfo> {
    let parts: Vec<&str> = input.split('/').collect();

    if parts.len() != 6 || parts[0] != "m" {
        return None;
    }

    let (purpose, purpose_hardened) = parse_component(parts[1])?;
    let (coin_type, coin_hardened) = parse_component(parts[2])?;
    let (account, account_hardened) = parse_component(parts[3])?;
    let (change, change_hardened) = parse_component(parts[4])?;
    let (address_index, index_hardened) = parse_component(parts[5])?;

    if purpose != 44
        || !purpose_hardened
        || !coin_hardened
        || !account_hardened
        || change_hardened
        || index_hardened
    {
        return None;
    }

    let likely_chain = match coin_type {
        0 => Chain::Bitcoin,
        60 => Chain::Ethereum,
        _ => Chain::Unknown,
    };

    Some(DerivationInfo {
        purpose,
        coin_type,
        account,
        change,
        address_index,
        likely_chain,
    })
}

fn print_address_report(address: &str) {
    println!("Wallet Recovery Diagnostics");
    println!("---------------------------");
    println!("Address: {}", address);

    match detect_chain(address) {
        Chain::Ethereum => {
            println!("Chain: Ethereum");
            println!("Status: valid address format");
        }
        Chain::Bitcoin => {
            println!("Chain: Bitcoin");
            println!("Status: valid address format");
        }
        Chain::Unknown => {
            println!("Chain: unknown");
            println!("Status: invalid or unsupported address");
        }
    }
}

fn print_path_report(path: &str) {
    println!("Wallet Recovery Diagnostics");
    println!("---------------------------");
    println!("Derivation path: {}", path);

    match analyze_bip44_path(path) {
        Some(info) => {
            println!("Status: valid BIP44 path");
            println!("Purpose: {}", info.purpose);
            println!("Coin type: {}", info.coin_type);
            println!("Account: {}", info.account);
            println!("Change: {}", info.change);
            println!("Address index: {}", info.address_index);

            match info.likely_chain {
                Chain::Bitcoin => println!("Likely chain: Bitcoin"),
                Chain::Ethereum => println!("Likely chain: Ethereum"),
                Chain::Unknown => println!("Likely chain: unknown"),
            }
        }
        None => {
            println!("Status: invalid or unsupported BIP44 path");
        }
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() != 2 {
        eprintln!("Usage:");
        eprintln!("  cargo run -- <wallet-address>");
        eprintln!("  cargo run -- \"<BIP44-derivation-path>\"");
        std::process::exit(1);
    }

    let input = args[1].trim();

    if input.starts_with("m/") {
        print_path_report(input);
    } else {
        print_address_report(input);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_ethereum_address() {
        let address = "0x0000000000000000000000000000000000000000";
        assert_eq!(detect_chain(address), Chain::Ethereum);
    }

    #[test]
    fn detects_bitcoin_address() {
        let address = "1BoatSLRHtKNngkdXEeobR76b53LETtpyT";
        assert_eq!(detect_chain(address), Chain::Bitcoin);
    }

    #[test]
    fn rejects_invalid_address() {
        assert_eq!(detect_chain("not-a-wallet"), Chain::Unknown);
    }

    #[test]
    fn detects_ethereum_bip44_path() {
        let info = analyze_bip44_path("m/44'/60'/0'/0/0").unwrap();

        assert_eq!(info.purpose, 44);
        assert_eq!(info.coin_type, 60);
        assert_eq!(info.account, 0);
        assert_eq!(info.change, 0);
        assert_eq!(info.address_index, 0);
        assert_eq!(info.likely_chain, Chain::Ethereum);
    }

    #[test]
    fn detects_bitcoin_bip44_path() {
        let info = analyze_bip44_path("m/44'/0'/0'/0/0").unwrap();

        assert_eq!(info.coin_type, 0);
        assert_eq!(info.likely_chain, Chain::Bitcoin);
    }

    #[test]
    fn rejects_invalid_bip44_path() {
        assert!(analyze_bip44_path("m/44/60/0/0/0").is_none());
    }
}
