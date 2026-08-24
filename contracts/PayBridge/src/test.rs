#![cfg(test)]

extern crate std;

use crate::{
    InvoiceStatus,
    PayBridge,
    PayBridgeClient,
};

use soroban_sdk::{
    testutils::Address as _,
    token,
    Address,
    Env,
};

/// Creates a complete local test environment:
///
/// - PayBridge contract
/// - Test Stellar asset
/// - Buyer
/// - Freelancer
/// - Buyer receives 1,000 test tokens
fn setup<'a>(
    env: &'a Env,
) -> (
    PayBridgeClient<'a>,
    token::Client<'a>,
    Address,
    Address,
    Address,
) {
    let admin = Address::generate(env);
    let buyer = Address::generate(env);
    let seller = Address::generate(env);

    // Create a local Stellar Asset Contract for testing.
    let sac = env.register_stellar_asset_contract_v2(admin);

    let token = token::Client::new(
        env,
        &sac.address(),
    );

    let issuer = token::StellarAssetClient::new(
        env,
        &sac.address(),
    );

    // Register PayBridge.
    let contract_id = env.register(
        PayBridge {},
        (),
    );

    let contract = PayBridgeClient::new(
        env,
        &contract_id,
    );

    // Tell PayBridge which token to use.
    contract.initialize(&sac.address());

    // Give the buyer 1,000 test tokens.
    issuer.mint(
        &buyer,
        &1_000,
    );

    (
        contract,
        token,
        buyer,
        seller,
        sac.address(),
    )
}

/// Test 1:
/// Happy path.
///
/// Client:
/// 1. Creates invoice
/// 2. Funds invoice
/// 3. Releases invoice
///
/// Freelancer receives the money.
#[test]
fn test_happy_path() {
    let env = Env::default();

    env.mock_all_auths();

    let (
        contract,
        token,
        buyer,
        seller,
        _token_address,
    ) = setup(&env);

    let deadline =
        env.ledger().timestamp() + 3_600;

    // Create $600 invoice.
    contract.create_invoice(
        &1,
        &buyer,
        &seller,
        &600,
        &deadline,
    );

    // Client deposits $600 into escrow.
    contract.fund_invoice(
        &1,
        &buyer,
    );

    // Client approves completed work.
    contract.release_invoice(
        &1,
        &buyer,
    );

    // Buyer started with 1,000.
    // Buyer paid 600.
    assert_eq!(
        token.balance(&buyer),
        400
    );

    // Freelancer received 600.
    assert_eq!(
        token.balance(&seller),
        600
    );
}

/// Test 2:
/// Security edge case.
///
/// An attacker cannot release someone else's invoice.
#[test]
#[should_panic]
fn test_unauthorized_release() {
    let env = Env::default();

    env.mock_all_auths();

    let (
        contract,
        _token,
        buyer,
        seller,
        _token_address,
    ) = setup(&env);

    let attacker =
        Address::generate(&env);

    let deadline =
        env.ledger().timestamp() + 3_600;

    contract.create_invoice(
        &1,
        &buyer,
        &seller,
        &600,
        &deadline,
    );

    contract.fund_invoice(
        &1,
        &buyer,
    );

    // Attacker attempts to steal the payment.
    contract.release_invoice(
        &1,
        &attacker,
    );
}

/// Test 3:
/// State verification.
///
/// After funding, the contract storage must
/// say that the invoice is Funded.
#[test]
fn test_state_verification() {
    let env = Env::default();

    env.mock_all_auths();

    let (
        contract,
        _token,
        buyer,
        seller,
        _token_address,
    ) = setup(&env);

    let deadline =
        env.ledger().timestamp() + 3_600;

    contract.create_invoice(
        &5,
        &buyer,
        &seller,
        &500,
        &deadline,
    );

    contract.fund_invoice(
        &5,
        &buyer,
    );

    let invoice =
        contract.get_invoice(&5)
            .unwrap();

    assert_eq!(
        invoice.amount,
        500
    );

    assert_eq!(
        invoice.status,
        InvoiceStatus::Funded
    );

    assert_eq!(
        invoice.buyer,
        buyer
    );

    assert_eq!(
        invoice.seller,
        seller
    );
}

/// Test 4:
/// Duplicate invoice IDs cannot overwrite
/// an existing invoice.
#[test]
#[should_panic]
fn test_duplicate_invoice() {
    let env = Env::default();

    env.mock_all_auths();

    let (
        contract,
        _token,
        buyer,
        seller,
        _token_address,
    ) = setup(&env);

    let deadline =
        env.ledger().timestamp() + 3_600;

    contract.create_invoice(
        &1,
        &buyer,
        &seller,
        &100,
        &deadline,
    );

    // Same invoice ID must fail.
    contract.create_invoice(
        &1,
        &buyer,
        &seller,
        &100,
        &deadline,
    );
}

/// Test 5:
/// Refund path.
///
/// After the deadline passes, the buyer can
/// reclaim escrowed money.
#[test]
fn test_refund_after_deadline() {
    let env = Env::default();

    env.mock_all_auths();

    let (
        contract,
        token,
        buyer,
        seller,
        _token_address,
    ) = setup(&env);

    let deadline =
        env.ledger().timestamp() + 100;

    contract.create_invoice(
        &10,
        &buyer,
        &seller,
        &700,
        &deadline,
    );

    contract.fund_invoice(
        &10,
        &buyer,
    );

    // Move the test ledger beyond the deadline.
    env.ledger().set_timestamp(
        deadline + 1
    );

    contract.refund_invoice(
        &10,
        &buyer,
    );

    // Buyer gets the 700 back.
    assert_eq!(
        token.balance(&buyer),
        1_000
    );

    // Freelancer received nothing.
    assert_eq!(
        token.balance(&seller),
        0
    );

    assert_eq!(
        contract.get_invoice(&10)
            .unwrap()
            .status,
        InvoiceStatus::Refunded
    );
}