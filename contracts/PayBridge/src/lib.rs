#![no_std]

use soroban_sdk::{
    contract, contractimpl, contracttype, token, Address, Env,
};

/// The lifecycle of a PayBridge freelance invoice.
#[derive(Clone, PartialEq, Eq)]
#[contracttype]
pub enum InvoiceStatus {
    /// Invoice exists but has not been funded.
    Created,

    /// Client has deposited the payment into escrow.
    Funded,

    /// Client approved the work and freelancer was paid.
    Released,

    /// Client reclaimed the money after the deadline.
    Refunded,
}

/// All information stored for one freelance invoice.
#[derive(Clone)]
#[contracttype]
pub struct Invoice {
    /// The client who must fund and release the invoice.
    pub buyer: Address,

    /// The freelancer who receives the payment.
    pub seller: Address,

    /// Amount of the configured Stellar asset.
    pub amount: i128,

    /// Ledger timestamp after which a refund is allowed.
    pub deadline: u64,

    /// Current invoice state.
    pub status: InvoiceStatus,
}

/// Keys used by the contract's storage.
#[derive(Clone)]
#[contracttype]
pub enum DataKey {
    /// The Stellar token contract used for payments.
    Token,

    /// A freelance invoice identified by its ID.
    Invoice(u64),
}

#[contract]
pub struct PayBridge;

#[contractimpl]
impl PayBridge {
    /// Initialize PayBridge with the Stellar asset/token contract
    /// that will be used for escrow payments.
    ///
    /// This should normally be called once immediately after deployment.
    pub fn initialize(env: Env, token: Address) {
        if env.storage().instance().has(&DataKey::Token) {
            panic!("already initialized");
        }

        env.storage()
            .instance()
            .set(&DataKey::Token, &token);
    }

    /// Create an invoice without funding it.
    ///
    /// This lets the client establish the job details first.
    pub fn create_invoice(
        env: Env,
        invoice_id: u64,
        buyer: Address,
        seller: Address,
        amount: i128,
        deadline: u64,
    ) {
        buyer.require_auth();

        if amount <= 0 {
            panic!("amount must be positive");
        }

        if deadline <= env.ledger().timestamp() {
            panic!("deadline must be in the future");
        }

        let key = DataKey::Invoice(invoice_id);

        if env.storage().persistent().has(&key) {
            panic!("invoice already exists");
        }

        let invoice = Invoice {
            buyer,
            seller,
            amount,
            deadline,
            status: InvoiceStatus::Created,
        };

        env.storage()
            .persistent()
            .set(&key, &invoice);
    }

    /// Move the client's payment into the PayBridge escrow.
    ///
    /// After this succeeds, the freelancer knows the agreed
    /// payment is secured by the Soroban contract.
    pub fn fund_invoice(
        env: Env,
        invoice_id: u64,
        buyer: Address,
    ) {
        buyer.require_auth();

        let key = DataKey::Invoice(invoice_id);

        let mut invoice: Invoice = env
            .storage()
            .persistent()
            .get(&key)
            .unwrap();

        if invoice.buyer != buyer {
            panic!("caller is not the buyer");
        }

        if invoice.status != InvoiceStatus::Created {
            panic!("invoice cannot be funded");
        }

        if env.ledger().timestamp() >= invoice.deadline {
            panic!("invoice deadline has passed");
        }

        let token = env
            .storage()
            .instance()
            .get::<_, Address>(&DataKey::Token)
            .unwrap();

        let token_client = token::Client::new(&env, &token);

        // Transfer the payment from the client into escrow.
        token_client.transfer(
            &buyer,
            &env.current_contract_address(),
            &invoice.amount,
        );

        invoice.status = InvoiceStatus::Funded;

        env.storage()
            .persistent()
            .set(&key, &invoice);
    }

    /// Release the escrowed payment to the freelancer.
    ///
    /// Only the original client can approve the payment.
    pub fn release_invoice(
        env: Env,
        invoice_id: u64,
        buyer: Address,
    ) {
        buyer.require_auth();

        let key = DataKey::Invoice(invoice_id);

        let mut invoice: Invoice = env
            .storage()
            .persistent()
            .get(&key)
            .unwrap();

        if invoice.buyer != buyer {
            panic!("caller is not the buyer");
        }

        if invoice.status != InvoiceStatus::Funded {
            panic!("invoice is not funded");
        }

        let token = env
            .storage()
            .instance()
            .get::<_, Address>(&DataKey::Token)
            .unwrap();

        let token_client = token::Client::new(&env, &token);

        // Transfer escrowed funds to the freelancer.
        token_client.transfer(
            &env.current_contract_address(),
            &invoice.seller,
            &invoice.amount,
        );

        invoice.status = InvoiceStatus::Released;

        env.storage()
            .persistent()
            .set(&key, &invoice);
    }

    /// Refund the client after the invoice deadline.
    ///
    /// This protects the client if the freelancer never completes
    /// the work and the client never releases the payment.
    pub fn refund_invoice(
        env: Env,
        invoice_id: u64,
        buyer: Address,
    ) {
        buyer.require_auth();

        let key = DataKey::Invoice(invoice_id);

        let mut invoice: Invoice = env
            .storage()
            .persistent()
            .get(&key)
            .unwrap();

        if invoice.buyer != buyer {
            panic!("caller is not the buyer");
        }

        if invoice.status != InvoiceStatus::Funded {
            panic!("invoice is not funded");
        }

        if env.ledger().timestamp() < invoice.deadline {
            panic!("deadline has not passed");
        }

        let token = env
            .storage()
            .instance()
            .get::<_, Address>(&DataKey::Token)
            .unwrap();

        let token_client = token::Client::new(&env, &token);

        // Return the escrowed funds to the client.
        token_client.transfer(
            &env.current_contract_address(),
            &buyer,
            &invoice.amount,
        );

        invoice.status = InvoiceStatus::Refunded;

        env.storage()
            .persistent()
            .set(&key, &invoice);
    }

    /// Read an invoice from contract storage.
    ///
    /// The frontend uses this to display the invoice status.
    pub fn get_invoice(
        env: Env,
        invoice_id: u64,
    ) -> Option<Invoice> {
        env.storage()
            .persistent()
            .get(&DataKey::Invoice(invoice_id))
    }
}