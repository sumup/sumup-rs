// The contents of this file are generated; do not modify them.

//! Transactions represent completed or attempted payment operations processed for a merchant account. A transaction contains the core payment result, such as the amount, currency, payment method, creation time, and current high-level status.
//!
//! In addition to the main payment outcome, a transaction can contain related events that describe what happened after the original payment attempt. These events provide visibility into the financial lifecycle of the transaction, for example:
//! - `PAYOUT`: the payment being prepared for payout or included in a payout to the merchant
//! - `REFUND`: money returned to the payer
//! - `CHARGE_BACK`: money reversed after the original payment
//! - `PAYOUT_DEDUCTION`: an amount deducted from a payout to cover a refund or chargeback
//!
//! From an integrator's perspective, transactions are the authoritative record of payment outcomes. Use this tag to:
//! - list transactions for reporting, reconciliation, and customer support workflows
//! - retrieve a single transaction when you need the latest payment details
//! - inspect `simple_status` for the current merchant-facing outcome of the payment
//! - inspect `events` or `transaction_events` when you need refund, payout, or chargeback history
//!
//! Typical workflow:
//! - create and process payments through the Checkouts endpoints
//! - use the Transactions endpoints to read the resulting payment records
//! - use the returned statuses and events to update your own order, accounting, or support systems
use super::common::*;
/// Details of the payment card.
#[derive(
    Debug,
    Clone,
    Default,
    PartialEq,
    serde::Serialize,
    serde::Deserialize,
    typed_builder::TypedBuilder,
)]
#[builder(doc)]
pub struct CardResponse {
    /// Last 4 digits of the payment card number.
    ///
    /// Constraints:
    /// - read-only
    /// - min length: 4
    /// - max length: 4
    ///
    /// Example: `3456`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(
            strip_option,
            into,
            doc = "Sets [`last_4_digits`](CardResponse::last_4_digits)."
        )
    )]
    pub last_4_digits: Option<String>,
    /// Payment Account Reference (PAR) defined by [EMVCo](https://www.emvco.com/emv-technologies/payment-tokenisation/). It links a card's primary account number (PAN) with its affiliated payment tokens, allowing transactions made with the physical card and tokenized versions of that card, such as digital wallets, to be correlated when PAR is available.
    ///
    /// This reference cannot be used to initiate a payment and is separate from the saved payment instrument `token` used to process checkouts. Returned only when available for the card; integrations must handle its absence.
    ///
    /// Example: `5665ABCDEFGHIJKLMNOPQRSTUVWXY`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(
            strip_option,
            into,
            doc = "Sets [`payment_account_reference`](CardResponse::payment_account_reference)."
        )
    )]
    pub payment_account_reference: Option<String>,
    #[serde(rename = "type")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(strip_option, doc = "Sets [`r#type`](CardResponse::r#type).")
    )]
    pub r#type: Option<CardType>,
}
/// Details of the device used to create the transaction.
#[derive(
    Debug,
    Clone,
    Default,
    PartialEq,
    serde::Serialize,
    serde::Deserialize,
    typed_builder::TypedBuilder,
)]
#[builder(doc)]
pub struct Device {
    /// Device model.
    ///
    /// Example: `GT-I9300`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(strip_option, into, doc = "Sets [`model`](Device::model).")
    )]
    pub model: Option<String>,
    /// Device name.
    ///
    /// Example: `m0xx`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(strip_option, into, doc = "Sets [`name`](Device::name).")
    )]
    pub name: Option<String>,
    /// Device OS.
    ///
    /// Example: `Android`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(strip_option, into, doc = "Sets [`system_name`](Device::system_name).")
    )]
    pub system_name: Option<String>,
    /// Device OS version.
    ///
    /// Example: `4.3`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(
            strip_option,
            into,
            doc = "Sets [`system_version`](Device::system_version)."
        )
    )]
    pub system_version: Option<String>,
    /// Device UUID.
    ///
    /// Example: `3ae2a6b7-fb0d-3b50-adbf-cb7e2db30cd2`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(strip_option, into, doc = "Sets [`uuid`](Device::uuid).")
    )]
    pub uuid: Option<String>,
}
/// Details of the ELV card account associated with the transaction.
#[derive(
    Debug,
    Clone,
    Default,
    PartialEq,
    serde::Serialize,
    serde::Deserialize,
    typed_builder::TypedBuilder,
)]
#[builder(doc)]
pub struct ElvCardAccount {
    /// ELV IBAN.
    ///
    /// Example: `DE60870962140012345674`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(strip_option, into, doc = "Sets [`iban`](ElvCardAccount::iban).")
    )]
    pub iban: Option<String>,
    /// ELV card account number last 4 digits.
    ///
    /// Example: `5674`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(
            strip_option,
            into,
            doc = "Sets [`last_4_digits`](ElvCardAccount::last_4_digits)."
        )
    )]
    pub last_4_digits: Option<String>,
    /// ELV card sequence number.
    ///
    /// Example: `1`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(
            strip_option,
            doc = "Sets [`sequence_no`](ElvCardAccount::sequence_no)."
        )
    )]
    pub sequence_no: Option<i64>,
    /// ELV card sort code.
    ///
    /// Example: `87096214`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(
            strip_option,
            into,
            doc = "Sets [`sort_code`](ElvCardAccount::sort_code)."
        )
    )]
    pub sort_code: Option<String>,
}
/// How the payment details were captured, for example `chip` or `contactless` for card-present payments and `customer entry` for card details entered by the payer. For wallet and alternative payment methods, this can identify the method, such as `apple pay` or `blik`.
///
/// Example: `customer entry`
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum EntryMode {
    #[serde(rename = "none")]
    None,
    #[serde(rename = "magstripe")]
    Magstripe,
    #[serde(rename = "chip")]
    Chip,
    #[serde(rename = "manual entry")]
    ManualEntry,
    #[serde(rename = "customer entry")]
    CustomerEntry,
    #[serde(rename = "magstripe fallback")]
    MagstripeFallback,
    #[serde(rename = "contactless")]
    Contactless,
    #[serde(rename = "moto")]
    Moto,
    #[serde(rename = "contactless magstripe")]
    ContactlessMagstripe,
    #[serde(rename = "boleto")]
    Boleto,
    #[serde(rename = "direct debit")]
    DirectDebit,
    #[serde(rename = "sofort")]
    Sofort,
    #[serde(rename = "ideal")]
    Ideal,
    #[serde(rename = "bancontact")]
    Bancontact,
    #[serde(rename = "eps")]
    Eps,
    #[serde(rename = "mybank")]
    Mybank,
    #[serde(rename = "satispay")]
    Satispay,
    #[serde(rename = "blik")]
    Blik,
    #[serde(rename = "p24")]
    P24,
    #[serde(rename = "giropay")]
    Giropay,
    #[serde(rename = "pix")]
    Pix,
    #[serde(rename = "qr code pix")]
    QrCodePix,
    #[serde(rename = "apple pay")]
    ApplePay,
    #[serde(rename = "google pay")]
    GooglePay,
    #[serde(rename = "sumup gift card")]
    SumupGiftCard,
    #[serde(rename = "paypal")]
    Paypal,
    #[serde(rename = "twint")]
    Twint,
    #[serde(rename = "iris")]
    Iris,
    #[serde(rename = "sumup pay")]
    SumupPay,
    #[serde(rename = "na")]
    Na,
    #[serde(untagged)]
    Other(String),
}
/// Details of a link to a related resource.
#[derive(
    Debug,
    Clone,
    Default,
    PartialEq,
    serde::Serialize,
    serde::Deserialize,
    typed_builder::TypedBuilder,
)]
#[builder(doc)]
pub struct Link {
    /// URL for accessing the related resource.
    ///
    /// Constraints:
    /// - format: `uri`
    ///
    /// Example: `https://api.sumup.com/v1.0/merchants/MH4H92C7/payments/4ffb8dfc-7f2b-413d-a497-2ad00766585e/refunds`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(strip_option, into, doc = "Sets [`href`](Link::href).")
    )]
    pub href: Option<String>,
    /// Maximum amount allowed for a refund, in major units.
    ///
    /// Example: `10.1`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(strip_option, doc = "Sets [`max_amount`](Link::max_amount).")
    )]
    pub max_amount: Option<f32>,
    /// Minimum amount allowed for a refund, in major units.
    ///
    /// Example: `0.01`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(strip_option, doc = "Sets [`min_amount`](Link::min_amount).")
    )]
    pub min_amount: Option<f32>,
    /// Relation of the linked resource to the current resource.
    ///
    /// Example: `refund`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(default, setter(strip_option, into, doc = "Sets [`rel`](Link::rel)."))]
    pub rel: Option<String>,
    /// Media type of the linked resource.
    ///
    /// Example: `application/json`
    #[serde(rename = "type")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(strip_option, into, doc = "Sets [`r#type`](Link::r#type).")
    )]
    pub r#type: Option<String>,
}
/// Product details associated with a transaction.
#[derive(
    Debug,
    Clone,
    Default,
    PartialEq,
    serde::Serialize,
    serde::Deserialize,
    typed_builder::TypedBuilder,
)]
#[builder(doc)]
pub struct Product {
    /// Product name.
    ///
    /// Example: `Purchase reader for merchant with code ME3FCAVF`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(strip_option, into, doc = "Sets [`name`](Product::name).")
    )]
    pub name: Option<String>,
    /// Product price.
    ///
    /// Constraints:
    /// - format: `decimal`
    ///
    /// Example: `100`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(default, setter(strip_option, doc = "Sets [`price`](Product::price)."))]
    pub price: Option<f64>,
    /// Human-readable label for the product price.
    ///
    /// Example: `EUR 100.00`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(
            strip_option,
            into,
            doc = "Sets [`price_label`](Product::price_label)."
        )
    )]
    pub price_label: Option<String>,
    /// Product price including VAT.
    ///
    /// Constraints:
    /// - format: `decimal`
    ///
    /// Example: `119`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(
            strip_option,
            doc = "Sets [`price_with_vat`](Product::price_with_vat)."
        )
    )]
    pub price_with_vat: Option<f64>,
    /// Product quantity.
    ///
    /// Example: `1`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(strip_option, doc = "Sets [`quantity`](Product::quantity).")
    )]
    pub quantity: Option<i64>,
    /// VAT amount for a single product.
    ///
    /// Constraints:
    /// - format: `decimal`
    ///
    /// Example: `19`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(
            strip_option,
            doc = "Sets [`single_vat_amount`](Product::single_vat_amount)."
        )
    )]
    pub single_vat_amount: Option<f64>,
    /// Total price calculated as the product price multiplied by the quantity.
    ///
    /// Constraints:
    /// - format: `decimal`
    ///
    /// Example: `100`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(strip_option, doc = "Sets [`total_price`](Product::total_price).")
    )]
    pub total_price: Option<f64>,
    /// Total product price including VAT.
    ///
    /// Constraints:
    /// - format: `decimal`
    ///
    /// Example: `119`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(
            strip_option,
            doc = "Sets [`total_with_vat`](Product::total_with_vat)."
        )
    )]
    pub total_with_vat: Option<f64>,
    /// Total VAT amount for the product quantity.
    ///
    /// Constraints:
    /// - format: `decimal`
    ///
    /// Example: `19`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(strip_option, doc = "Sets [`vat_amount`](Product::vat_amount).")
    )]
    pub vat_amount: Option<f64>,
    /// VAT rate as a decimal fraction, for example `0.19` for 19%.
    ///
    /// Constraints:
    /// - format: `decimal`
    ///
    /// Example: `0.19`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(strip_option, doc = "Sets [`vat_rate`](Product::vat_rate).")
    )]
    pub vat_rate: Option<f64>,
}
/// High-level transaction event details.
#[derive(
    Debug,
    Clone,
    Default,
    PartialEq,
    serde::Serialize,
    serde::Deserialize,
    typed_builder::TypedBuilder,
)]
#[builder(doc)]
pub struct TransactionEvent {
    /// Amount associated with the transaction event, in major units.
    ///
    /// Example: `10.1`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(strip_option, doc = "Sets [`amount`](TransactionEvent::amount).")
    )]
    pub amount: Option<f32>,
    /// Amount deducted from the merchant for the event, in major units.
    ///
    /// Example: `10.1`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(
            strip_option,
            doc = "Sets [`deducted_amount`](TransactionEvent::deducted_amount)."
        )
    )]
    pub deducted_amount: Option<f32>,
    /// Fee deducted from the merchant for the event, in major units.
    ///
    /// Example: `0.25`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(
            strip_option,
            doc = "Sets [`deducted_fee_amount`](TransactionEvent::deducted_fee_amount)."
        )
    )]
    pub deducted_fee_amount: Option<f32>,
    /// Fee associated with the transaction event, in major units.
    ///
    /// Example: `0.25`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(
            strip_option,
            doc = "Sets [`fee_amount`](TransactionEvent::fee_amount)."
        )
    )]
    pub fee_amount: Option<f32>,
    /// Numeric identifier of a transaction event. Use it as `tx_event_id` when requesting receipt details for a specific event. This is separate from the transaction ID and the transaction history pagination references.
    ///
    /// Example: `9567461191`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(strip_option, doc = "Sets [`id`](TransactionEvent::id).")
    )]
    pub id: Option<i64>,
    /// Consecutive number of the installment associated with the event.
    ///
    /// Example: `1`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(
            strip_option,
            doc = "Sets [`installment_number`](TransactionEvent::installment_number)."
        )
    )]
    pub installment_number: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(strip_option, doc = "Sets [`status`](TransactionEvent::status).")
    )]
    pub status: Option<TransactionEventStatus>,
    /// The timestamp of when the transaction event occurred.
    ///
    /// Example: `2020-05-25T10:49:42.784Z`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(strip_option, doc = "Sets [`timestamp`](TransactionEvent::timestamp).")
    )]
    pub timestamp: Option<crate::datetime::DateTime>,
    /// Unique identifier of the transaction.
    ///
    /// Example: `410fc44a-5956-44e1-b5cc-19c6f8d727a4`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(
            strip_option,
            into,
            doc = "Sets [`transaction_id`](TransactionEvent::transaction_id)."
        )
    )]
    pub transaction_id: Option<String>,
    #[serde(rename = "type")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(strip_option, doc = "Sets [`r#type`](TransactionEvent::r#type).")
    )]
    pub r#type: Option<TransactionEventType>,
}
/// Detailed information about a transaction event.
#[derive(
    Debug,
    Clone,
    Default,
    PartialEq,
    serde::Serialize,
    serde::Deserialize,
    typed_builder::TypedBuilder,
)]
#[builder(doc)]
pub struct TransactionEventDetails {
    /// Amount of the event in major units of the associated transaction's currency.
    ///
    /// Constraints:
    /// - format: `decimal`
    ///
    /// Example: `58.8`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(
            strip_option,
            doc = "Sets [`amount`](TransactionEventDetails::amount)."
        )
    )]
    pub amount: Option<f64>,
    /// Date when the transaction event occurred.
    ///
    /// Example: `2020-05-25`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(strip_option, doc = "Sets [`date`](TransactionEventDetails::date).")
    )]
    pub date: Option<crate::datetime::Date>,
    /// Date when the transaction event is due to occur.
    ///
    /// Example: `2020-05-25`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(
            strip_option,
            doc = "Sets [`due_date`](TransactionEventDetails::due_date)."
        )
    )]
    pub due_date: Option<crate::datetime::Date>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(
            strip_option,
            doc = "Sets [`event_type`](TransactionEventDetails::event_type)."
        )
    )]
    pub event_type: Option<TransactionEventType>,
    /// Numeric identifier of a transaction event. Use it as `tx_event_id` when requesting receipt details for a specific event. This is separate from the transaction ID and the transaction history pagination references.
    ///
    /// Example: `9567461191`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(strip_option, doc = "Sets [`id`](TransactionEventDetails::id).")
    )]
    pub id: Option<i64>,
    /// Consecutive number of the installment that is paid. Applicable only to payout events, i.e. `event_type = PAYOUT`.
    ///
    /// Example: `1`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(
            strip_option,
            doc = "Sets [`installment_number`](TransactionEventDetails::installment_number)."
        )
    )]
    pub installment_number: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(
            strip_option,
            doc = "Sets [`status`](TransactionEventDetails::status)."
        )
    )]
    pub status: Option<TransactionEventDetailsStatus>,
    /// Date and time of the transaction event.
    ///
    /// Example: `2020-05-25T10:49:42.784Z`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(
            strip_option,
            doc = "Sets [`timestamp`](TransactionEventDetails::timestamp)."
        )
    )]
    pub timestamp: Option<crate::datetime::DateTime>,
}
/// Status of a detailed transaction event in `transaction_events`.
/// For example, a payout can have status `PAYOUT_CREATED` here while its status in `events` is `SCHEDULED`.
///
/// Example: `PAYOUT_CREATED`
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum TransactionEventDetailsStatus {
    #[serde(rename = "AUTH")]
    Auth,
    #[serde(rename = "CHARGEBACK_COLLECTED")]
    ChargebackCollected,
    #[serde(rename = "CHARGEBACK_REVERSAL")]
    ChargebackReversal,
    #[serde(rename = "CHARGE_BACK")]
    ChargeBack,
    #[serde(rename = "MISMATCHED")]
    Mismatched,
    #[serde(rename = "NON_COLLECTION")]
    NonCollection,
    #[serde(rename = "PAID_OUT")]
    PaidOut,
    #[serde(rename = "PAYOUT_CALCULATED")]
    PayoutCalculated,
    #[serde(rename = "PAYOUT_CREATED")]
    PayoutCreated,
    #[serde(rename = "PAYOUT_FAILED")]
    PayoutFailed,
    #[serde(rename = "PENDING")]
    Pending,
    #[serde(rename = "RECONCILED")]
    Reconciled,
    #[serde(rename = "REFUNDED")]
    Refunded,
    #[serde(rename = "REFUND_PENDING")]
    RefundPending,
    #[serde(rename = "REPORTED_FRAUD")]
    ReportedFraud,
    #[serde(rename = "RETRIEVAL_REQUEST")]
    RetrievalRequest,
    #[serde(rename = "SETTLED")]
    Settled,
    #[serde(rename = "SETTLED_FOR_DECLINED")]
    SettledForDeclined,
    #[serde(rename = "WITHHELD")]
    Withheld,
    #[serde(untagged)]
    Other(String),
}
/// Full transaction resource with checkout, payout, and event details.
#[derive(
    Debug,
    Clone,
    Default,
    PartialEq,
    serde::Serialize,
    serde::Deserialize,
    typed_builder::TypedBuilder,
)]
#[builder(doc)]
pub struct TransactionFull {
    /// Total amount of the transaction in major units of `currency`, for example `10.1` for EUR 10.10.
    ///
    /// Example: `10.1`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(strip_option, doc = "Sets [`amount`](TransactionFull::amount).")
    )]
    pub amount: Option<f32>,
    /// Authorization code for the transaction sent by the payment card issuer or bank. Applicable only to card payments.
    ///
    /// Example: `053201`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(
            strip_option,
            into,
            doc = "Sets [`auth_code`](TransactionFull::auth_code)."
        )
    )]
    pub auth_code: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(strip_option, doc = "Sets [`card`](TransactionFull::card).")
    )]
    pub card: Option<CardResponse>,
    /// Client-supplied identifier of the transaction.
    ///
    /// Example: `urn:sumup:pos:sale:MNKKNGST:1D4E3B2D-111D-48D7-9AF0-832DAEF63DD7;2`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(
            strip_option,
            into,
            doc = "Sets [`client_transaction_id`](TransactionFull::client_transaction_id)."
        )
    )]
    pub client_transaction_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(strip_option, doc = "Sets [`currency`](TransactionFull::currency).")
    )]
    pub currency: Option<Currency>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(
            strip_option,
            doc = "Sets [`device_info`](TransactionFull::device_info)."
        )
    )]
    pub device_info: Option<Device>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(
            strip_option,
            doc = "Sets [`elv_account`](TransactionFull::elv_account)."
        )
    )]
    pub elv_account: Option<ElvCardAccount>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(
            strip_option,
            doc = "Sets [`entry_mode`](TransactionFull::entry_mode)."
        )
    )]
    pub entry_mode: Option<EntryMode>,
    /// Compact list of events related to the transaction.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(strip_option, doc = "Sets [`events`](TransactionFull::events).")
    )]
    pub events: Option<Vec<TransactionEvent>>,
    /// Total SumUp transaction fee in major units of the transaction's currency.
    ///
    /// Constraints:
    /// - format: `decimal`
    ///
    /// Example: `8`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(
            strip_option,
            doc = "Sets [`fee_amount`](TransactionFull::fee_amount)."
        )
    )]
    pub fee_amount: Option<f64>,
    /// External transaction identifier supplied by the client.
    ///
    /// Example: `J13253253x1`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(
            strip_option,
            into,
            doc = "Sets [`foreign_transaction_id`](TransactionFull::foreign_transaction_id)."
        )
    )]
    pub foreign_transaction_id: Option<String>,
    /// Indication of the precision of the geographical position received from the payment terminal.
    ///
    /// Example: `5`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(
            strip_option,
            doc = "Sets [`horizontal_accuracy`](TransactionFull::horizontal_accuracy)."
        )
    )]
    pub horizontal_accuracy: Option<f32>,
    /// Unique identifier of the transaction.
    ///
    /// Example: `6b425463-3e1b-431d-83fa-1e51c2925e99`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(strip_option, into, doc = "Sets [`id`](TransactionFull::id).")
    )]
    pub id: Option<String>,
    /// Number of installments for a deferred payment.
    ///
    /// Constraints:
    /// - value >= 1
    ///
    /// Example: `1`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(
            strip_option,
            doc = "Sets [`installments_count`](TransactionFull::installments_count)."
        )
    )]
    pub installments_count: Option<i64>,
    /// Latitude value from the coordinates of the payment location (as received from the payment terminal reader).
    ///
    /// Constraints:
    /// - value >= -90
    /// - value <= 90
    ///
    /// Example: `52.520008`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(strip_option, doc = "Sets [`lat`](TransactionFull::lat).")
    )]
    pub lat: Option<f32>,
    /// List of hyperlinks for accessing related resources.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(strip_option, doc = "Sets [`links`](TransactionFull::links).")
    )]
    pub links: Option<Vec<Link>>,
    /// Local timestamp of when the transaction was created.
    ///
    /// Example: `2020-02-29T11:56:56+01:00`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(
            strip_option,
            doc = "Sets [`local_time`](TransactionFull::local_time)."
        )
    )]
    pub local_time: Option<crate::datetime::DateTime>,
    /// Details of the payment location as received from the payment terminal.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(strip_option, doc = "Sets [`location`](TransactionFull::location).")
    )]
    pub location: Option<TransactionFullLocation>,
    /// Longitude value from the coordinates of the payment location (as received from the payment terminal reader).
    ///
    /// Constraints:
    /// - value >= -180
    /// - value <= 180
    ///
    /// Example: `13.404954`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(strip_option, doc = "Sets [`lon`](TransactionFull::lon).")
    )]
    pub lon: Option<f32>,
    /// Unique code of the registered merchant to whom the payment is made.
    ///
    /// Example: `MH4H92C7`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(
            strip_option,
            into,
            doc = "Sets [`merchant_code`](TransactionFull::merchant_code)."
        )
    )]
    pub merchant_code: Option<String>,
    /// Internal SumUp identifier of the merchant.
    ///
    /// Example: `136902`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(
            strip_option,
            doc = "Sets [`merchant_id`](TransactionFull::merchant_id)."
        )
    )]
    pub merchant_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(
            strip_option,
            doc = "Sets [`payment_type`](TransactionFull::payment_type)."
        )
    )]
    pub payment_type: Option<PaymentType>,
    /// The date of the payout.
    ///
    /// Example: `2019-08-28`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(
            strip_option,
            doc = "Sets [`payout_date`](TransactionFull::payout_date)."
        )
    )]
    pub payout_date: Option<crate::datetime::Date>,
    /// Payout plan of the registered user at the time when the transaction was made.
    ///
    /// Example: `SINGLE_PAYMENT`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(
            strip_option,
            doc = "Sets [`payout_plan`](TransactionFull::payout_plan)."
        )
    )]
    pub payout_plan: Option<TransactionFullPayoutPlan>,
    /// Payout type for the transaction.
    ///
    /// Example: `BANK_ACCOUNT`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(
            strip_option,
            doc = "Sets [`payout_type`](TransactionFull::payout_type)."
        )
    )]
    pub payout_type: Option<TransactionFullPayoutType>,
    /// Number of payouts that are made to the registered user specified in the `user` property.
    ///
    /// Example: `1`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(
            strip_option,
            doc = "Sets [`payouts_received`](TransactionFull::payouts_received)."
        )
    )]
    pub payouts_received: Option<i64>,
    /// Total number of payouts to the registered user specified in the `user` property.
    ///
    /// Example: `1`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(
            strip_option,
            doc = "Sets [`payouts_total`](TransactionFull::payouts_total)."
        )
    )]
    pub payouts_total: Option<i64>,
    /// Whether the transaction was processed as credit or debit.
    ///
    /// Example: `CREDIT`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(
            strip_option,
            doc = "Sets [`process_as`](TransactionFull::process_as)."
        )
    )]
    pub process_as: Option<TransactionFullProcessAs>,
    /// Short description of the payment. The value is taken from the `description` property of the related checkout resource.
    ///
    /// Example: `Purchase`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(
            strip_option,
            into,
            doc = "Sets [`product_summary`](TransactionFull::product_summary)."
        )
    )]
    pub product_summary: Option<String>,
    /// List of products from the merchant's catalogue for which the transaction serves as a payment.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(strip_option, doc = "Sets [`products`](TransactionFull::products).")
    )]
    pub products: Option<Vec<Product>>,
    /// Simple name of the payment type.
    ///
    /// Example: `CARD`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(
            strip_option,
            doc = "Sets [`simple_payment_type`](TransactionFull::simple_payment_type)."
        )
    )]
    pub simple_payment_type: Option<TransactionFullSimplePaymentType>,
    /// High-level status of the transaction from the merchant's perspective.
    ///
    /// - `PENDING`: The payment has been initiated and is still being processed. A final outcome is not available yet.
    /// - `SUCCESSFUL`: The payment was completed successfully.
    /// - `PAID_OUT`: The payment was completed successfully and the funds have already been included in a payout to the merchant.
    /// - `FAILED`: The payment did not complete successfully.
    /// - `CANCELLED`: The payment was cancelled or reversed and is no longer payable or payable to the merchant.
    /// - `CANCEL_FAILED`: An attempt to cancel or reverse the payment was not completed successfully.
    /// - `REFUNDED`: The payment was refunded in full or in part.
    /// - `REFUND_FAILED`: An attempt to refund the payment was not completed successfully.
    /// - `CHARGEBACK`: The payment was subject to a chargeback.
    /// - `NON_COLLECTION`: The amount could not be collected from the merchant after a chargeback or related adjustment.
    ///
    /// Example: `SUCCESSFUL`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(
            strip_option,
            doc = "Sets [`simple_status`](TransactionFull::simple_status)."
        )
    )]
    pub simple_status: Option<TransactionFullSimpleStatus>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(strip_option, doc = "Sets [`status`](TransactionFull::status).")
    )]
    pub status: Option<TransactionStatus>,
    /// Indicates whether tax deduction is enabled for the transaction.
    ///
    /// Example: `true`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(
            strip_option,
            doc = "Sets [`tax_enabled`](TransactionFull::tax_enabled)."
        )
    )]
    pub tax_enabled: Option<bool>,
    /// The timestamp of when the transaction was created.
    ///
    /// Example: `2020-02-29T10:56:56.876Z`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(strip_option, doc = "Sets [`timestamp`](TransactionFull::timestamp).")
    )]
    pub timestamp: Option<crate::datetime::DateTime>,
    /// Tip included in the total transaction amount, in major units of the transaction's currency.
    ///
    /// Example: `3`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(
            strip_option,
            doc = "Sets [`tip_amount`](TransactionFull::tip_amount)."
        )
    )]
    pub tip_amount: Option<f32>,
    /// SumUp transaction code, for example `TEENSK4W2K`. Use it to look up the transaction with the `transaction_code` query parameter. This is separate from the transaction's `id` and the card issuer's `auth_code`.
    ///
    /// Example: `TEENSK4W2K`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(
            strip_option,
            into,
            doc = "Sets [`transaction_code`](TransactionFull::transaction_code)."
        )
    )]
    pub transaction_code: Option<String>,
    /// Detailed list of events related to the transaction.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(
            strip_option,
            doc = "Sets [`transaction_events`](TransactionFull::transaction_events)."
        )
    )]
    pub transaction_events: Option<Vec<TransactionEventDetails>>,
    /// Email address of the registered user (merchant) to whom the payment is made.
    ///
    /// Constraints:
    /// - format: `email`
    ///
    /// Example: `merchant@example.com`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(
            strip_option,
            into,
            doc = "Sets [`username`](TransactionFull::username)."
        )
    )]
    pub username: Option<String>,
    /// VAT included in the total transaction amount, in major units of the transaction's currency.
    ///
    /// Example: `6`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(
            strip_option,
            doc = "Sets [`vat_amount`](TransactionFull::vat_amount)."
        )
    )]
    pub vat_amount: Option<f32>,
    /// List of VAT rates applicable to the transaction.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(strip_option, doc = "Sets [`vat_rates`](TransactionFull::vat_rates).")
    )]
    pub vat_rates: Option<Vec<TransactionFullVatRatesItem>>,
    /// Verification method used for the transaction.
    ///
    /// Example: `none`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(
            strip_option,
            doc = "Sets [`verification_method`](TransactionFull::verification_method)."
        )
    )]
    pub verification_method: Option<TransactionFullVerificationMethod>,
}
/// Transaction entry returned in history listing responses.
#[derive(
    Debug,
    Clone,
    Default,
    PartialEq,
    serde::Serialize,
    serde::Deserialize,
    typed_builder::TypedBuilder,
)]
#[builder(doc)]
pub struct TransactionHistory {
    /// Total amount of the transaction in major units of `currency`, for example `10.1` for EUR 10.10.
    ///
    /// Example: `10.1`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(strip_option, doc = "Sets [`amount`](TransactionHistory::amount).")
    )]
    pub amount: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(
            strip_option,
            doc = "Sets [`card_type`](TransactionHistory::card_type)."
        )
    )]
    pub card_type: Option<CardType>,
    /// Client-supplied identifier of the transaction.
    ///
    /// Example: `urn:sumup:pos:sale:MNKKNGST:1D4E3B2D-111D-48D7-9AF0-832DAEF63DD7;2`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(
            strip_option,
            into,
            doc = "Sets [`client_transaction_id`](TransactionHistory::client_transaction_id)."
        )
    )]
    pub client_transaction_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(strip_option, doc = "Sets [`currency`](TransactionHistory::currency).")
    )]
    pub currency: Option<Currency>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(
            strip_option,
            doc = "Sets [`entry_mode`](TransactionHistory::entry_mode)."
        )
    )]
    pub entry_mode: Option<EntryMode>,
    /// Unique identifier of the transaction.
    ///
    /// Example: `6b425463-3e1b-431d-83fa-1e51c2925e99`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(strip_option, into, doc = "Sets [`id`](TransactionHistory::id).")
    )]
    pub id: Option<String>,
    /// Number of installments for a deferred payment.
    ///
    /// Constraints:
    /// - value >= 1
    ///
    /// Example: `1`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(
            strip_option,
            doc = "Sets [`installments_count`](TransactionHistory::installments_count)."
        )
    )]
    pub installments_count: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(
            strip_option,
            doc = "Sets [`payment_type`](TransactionHistory::payment_type)."
        )
    )]
    pub payment_type: Option<PaymentType>,
    /// Payout date (if paid out at once).
    ///
    /// Example: `2019-08-28`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(
            strip_option,
            doc = "Sets [`payout_date`](TransactionHistory::payout_date)."
        )
    )]
    pub payout_date: Option<crate::datetime::Date>,
    /// Payout plan of the registered user at the time when the transaction was made.
    ///
    /// Example: `SINGLE_PAYMENT`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(
            strip_option,
            doc = "Sets [`payout_plan`](TransactionHistory::payout_plan)."
        )
    )]
    pub payout_plan: Option<TransactionHistoryPayoutPlan>,
    /// Payout type.
    ///
    /// Example: `BANK_ACCOUNT`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(
            strip_option,
            doc = "Sets [`payout_type`](TransactionHistory::payout_type)."
        )
    )]
    pub payout_type: Option<TransactionHistoryPayoutType>,
    /// Number of payouts that are made to the registered user specified in the `user` property.
    ///
    /// Example: `1`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(
            strip_option,
            doc = "Sets [`payouts_received`](TransactionHistory::payouts_received)."
        )
    )]
    pub payouts_received: Option<i64>,
    /// Total number of payouts to the registered user specified in the `user` property.
    ///
    /// Example: `1`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(
            strip_option,
            doc = "Sets [`payouts_total`](TransactionHistory::payouts_total)."
        )
    )]
    pub payouts_total: Option<i64>,
    /// Short description of the payment. The value is taken from the `description` property of the related checkout resource.
    ///
    /// Example: `Purchase`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(
            strip_option,
            into,
            doc = "Sets [`product_summary`](TransactionHistory::product_summary)."
        )
    )]
    pub product_summary: Option<String>,
    /// Total amount refunded for this transaction, in major units of the transaction's currency.
    ///
    /// Constraints:
    /// - format: `decimal`
    ///
    /// Example: `0`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(
            strip_option,
            doc = "Sets [`refunded_amount`](TransactionHistory::refunded_amount)."
        )
    )]
    pub refunded_amount: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(strip_option, doc = "Sets [`status`](TransactionHistory::status).")
    )]
    pub status: Option<TransactionStatus>,
    /// The timestamp of when the transaction was created.
    ///
    /// Example: `2020-02-29T10:56:56.876Z`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(
            strip_option,
            doc = "Sets [`timestamp`](TransactionHistory::timestamp)."
        )
    )]
    pub timestamp: Option<crate::datetime::DateTime>,
    /// SumUp transaction code, for example `TEENSK4W2K`. Use it to look up the transaction with the `transaction_code` query parameter. This is separate from the transaction's `id` and the card issuer's `auth_code`.
    ///
    /// Example: `TEENSK4W2K`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(
            strip_option,
            into,
            doc = "Sets [`transaction_code`](TransactionHistory::transaction_code)."
        )
    )]
    pub transaction_code: Option<String>,
    /// Unique identifier of the transaction.
    ///
    /// Example: `410fc44a-5956-44e1-b5cc-19c6f8d727a4`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(
            strip_option,
            into,
            doc = "Sets [`transaction_id`](TransactionHistory::transaction_id)."
        )
    )]
    pub transaction_id: Option<String>,
    /// Type of the transaction for the registered user specified in the `user` property.
    ///
    /// Example: `PAYMENT`
    #[serde(rename = "type")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(strip_option, doc = "Sets [`r#type`](TransactionHistory::r#type).")
    )]
    pub r#type: Option<TransactionHistoryType>,
    /// Email address of the registered user (merchant) to whom the payment is made.
    ///
    /// Constraints:
    /// - format: `email`
    ///
    /// Example: `merchant@example.com`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(strip_option, into, doc = "Sets [`user`](TransactionHistory::user).")
    )]
    pub user: Option<String>,
}
/// Hypermedia link used for transaction history pagination.
#[derive(
    Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize, typed_builder::TypedBuilder,
)]
#[builder(doc)]
pub struct TransactionsHistoryLink {
    /// Query string to use with the transaction history endpoint when requesting the linked page. Preserve the returned pagination references and query parameters.
    ///
    /// Example: `limit=10&oldest_ref=090df9bf-93b7-40f1-8181-fbdb236568a1&order=ascending`
    #[builder(setter(into, doc = "Sets [`href`](TransactionsHistoryLink::href)."))]
    pub href: String,
    /// Pagination relation indicating which page the link retrieves, for example `next`.
    ///
    /// Example: `next`
    #[builder(setter(into, doc = "Sets [`rel`](TransactionsHistoryLink::rel)."))]
    pub rel: String,
}
/// Details of the payment location as received from the payment terminal.
#[derive(
    Debug,
    Clone,
    Default,
    PartialEq,
    serde::Serialize,
    serde::Deserialize,
    typed_builder::TypedBuilder,
)]
#[builder(doc)]
pub struct TransactionFullLocation {
    /// Indication of the precision of the geographical position received from the payment terminal.
    ///
    /// Example: `5`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(
            strip_option,
            doc = "Sets [`horizontal_accuracy`](TransactionFullLocation::horizontal_accuracy)."
        )
    )]
    pub horizontal_accuracy: Option<f32>,
    /// Latitude value from the coordinates of the payment location (as received from the payment terminal reader).
    ///
    /// Constraints:
    /// - value >= -90
    /// - value <= 90
    ///
    /// Example: `52.520008`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(strip_option, doc = "Sets [`lat`](TransactionFullLocation::lat).")
    )]
    pub lat: Option<f32>,
    /// Longitude value from the coordinates of the payment location (as received from the payment terminal reader).
    ///
    /// Constraints:
    /// - value >= -180
    /// - value <= 180
    ///
    /// Example: `13.404954`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(strip_option, doc = "Sets [`lon`](TransactionFullLocation::lon).")
    )]
    pub lon: Option<f32>,
}
/// Payout plan of the registered user at the time when the transaction was made.
///
/// Example: `SINGLE_PAYMENT`
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum TransactionFullPayoutPlan {
    #[serde(rename = "SINGLE_PAYMENT")]
    SinglePayment,
    #[serde(rename = "TRUE_INSTALLMENT")]
    TrueInstallment,
    #[serde(rename = "ACCELERATED_INSTALLMENT")]
    AcceleratedInstallment,
    #[serde(untagged)]
    Other(String),
}
/// Payout type for the transaction.
///
/// Example: `BANK_ACCOUNT`
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum TransactionFullPayoutType {
    #[serde(rename = "BANK_ACCOUNT")]
    BankAccount,
    #[serde(rename = "PREPAID_CARD")]
    PrepaidCard,
    #[serde(untagged)]
    Other(String),
}
/// Whether the transaction was processed as credit or debit.
///
/// Example: `CREDIT`
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum TransactionFullProcessAs {
    #[serde(rename = "CREDIT")]
    Credit,
    #[serde(rename = "DEBIT")]
    Debit,
    #[serde(untagged)]
    Other(String),
}
/// Simple name of the payment type.
///
/// Example: `CARD`
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum TransactionFullSimplePaymentType {
    #[serde(rename = "CASH")]
    Cash,
    #[serde(rename = "CC_SIGNATURE")]
    CcSignature,
    #[serde(rename = "ELV")]
    Elv,
    #[serde(rename = "ELV_WITHOUT_SIGNATURE")]
    ElvWithoutSignature,
    #[serde(rename = "CC_CUSTOMER_ENTERED")]
    CcCustomerEntered,
    #[serde(rename = "MANUAL_ENTRY")]
    ManualEntry,
    #[serde(rename = "EMV")]
    Emv,
    #[serde(rename = "RECURRING")]
    Recurring,
    #[serde(rename = "BALANCE")]
    Balance,
    #[serde(rename = "MOTO")]
    Moto,
    #[serde(rename = "BOLETO")]
    Boleto,
    #[serde(rename = "APM")]
    Apm,
    #[serde(rename = "BITCOIN")]
    Bitcoin,
    #[serde(rename = "CARD")]
    Card,
    #[serde(untagged)]
    Other(String),
}
/// High-level status of the transaction from the merchant's perspective.
///
/// - `PENDING`: The payment has been initiated and is still being processed. A final outcome is not available yet.
/// - `SUCCESSFUL`: The payment was completed successfully.
/// - `PAID_OUT`: The payment was completed successfully and the funds have already been included in a payout to the merchant.
/// - `FAILED`: The payment did not complete successfully.
/// - `CANCELLED`: The payment was cancelled or reversed and is no longer payable or payable to the merchant.
/// - `CANCEL_FAILED`: An attempt to cancel or reverse the payment was not completed successfully.
/// - `REFUNDED`: The payment was refunded in full or in part.
/// - `REFUND_FAILED`: An attempt to refund the payment was not completed successfully.
/// - `CHARGEBACK`: The payment was subject to a chargeback.
/// - `NON_COLLECTION`: The amount could not be collected from the merchant after a chargeback or related adjustment.
///
/// Example: `SUCCESSFUL`
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum TransactionFullSimpleStatus {
    #[serde(rename = "SUCCESSFUL")]
    Successful,
    #[serde(rename = "PAID_OUT")]
    PaidOut,
    #[serde(rename = "CANCEL_FAILED")]
    CancelFailed,
    #[serde(rename = "CANCELLED")]
    Cancelled,
    #[serde(rename = "CHARGEBACK")]
    Chargeback,
    #[serde(rename = "FAILED")]
    Failed,
    #[serde(rename = "REFUND_FAILED")]
    RefundFailed,
    #[serde(rename = "REFUNDED")]
    Refunded,
    #[serde(rename = "NON_COLLECTION")]
    NonCollection,
    #[serde(rename = "PENDING")]
    Pending,
    #[serde(untagged)]
    Other(String),
}
#[derive(
    Debug,
    Clone,
    Default,
    PartialEq,
    serde::Serialize,
    serde::Deserialize,
    typed_builder::TypedBuilder,
)]
#[builder(doc)]
pub struct TransactionFullVatRatesItem {
    /// Gross amount of products having this VAT rate applied.
    ///
    /// Constraints:
    /// - format: `decimal`
    ///
    /// Example: `1.42`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(
            strip_option,
            doc = "Sets [`gross`](TransactionFullVatRatesItem::gross)."
        )
    )]
    pub gross: Option<f64>,
    /// NET amount of products having this VAT rate applied.
    ///
    /// Constraints:
    /// - format: `decimal`
    ///
    /// Example: `1.36`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(strip_option, doc = "Sets [`net`](TransactionFullVatRatesItem::net).")
    )]
    pub net: Option<f64>,
    /// VAT rate.
    ///
    /// Constraints:
    /// - format: `decimal`
    ///
    /// Example: `0.045`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(
            strip_option,
            doc = "Sets [`rate`](TransactionFullVatRatesItem::rate)."
        )
    )]
    pub rate: Option<f64>,
    /// VAT amount of this rate applied.
    ///
    /// Constraints:
    /// - format: `decimal`
    ///
    /// Example: `0.06`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(strip_option, doc = "Sets [`vat`](TransactionFullVatRatesItem::vat).")
    )]
    pub vat: Option<f64>,
}
/// Verification method used for the transaction.
///
/// Example: `none`
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum TransactionFullVerificationMethod {
    #[serde(rename = "none")]
    None,
    #[serde(rename = "signature")]
    Signature,
    #[serde(rename = "offline PIN")]
    OfflinePin,
    #[serde(rename = "online PIN")]
    OnlinePin,
    #[serde(rename = "offline PIN + signature")]
    OfflinePinSignature,
    #[serde(rename = "na")]
    Na,
    #[serde(untagged)]
    Other(String),
}
/// Payout plan of the registered user at the time when the transaction was made.
///
/// Example: `SINGLE_PAYMENT`
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum TransactionHistoryPayoutPlan {
    #[serde(rename = "SINGLE_PAYMENT")]
    SinglePayment,
    #[serde(rename = "TRUE_INSTALLMENT")]
    TrueInstallment,
    #[serde(rename = "ACCELERATED_INSTALLMENT")]
    AcceleratedInstallment,
    #[serde(untagged)]
    Other(String),
}
/// Payout type.
///
/// Example: `BANK_ACCOUNT`
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum TransactionHistoryPayoutType {
    #[serde(rename = "BANK_ACCOUNT")]
    BankAccount,
    #[serde(rename = "PREPAID_CARD")]
    PrepaidCard,
    #[serde(untagged)]
    Other(String),
}
/// Type of the transaction for the registered user specified in the `user` property.
///
/// Example: `PAYMENT`
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum TransactionHistoryType {
    #[serde(rename = "PAYMENT")]
    Payment,
    #[serde(rename = "REFUND")]
    Refund,
    #[serde(rename = "CHARGE_BACK")]
    ChargeBack,
    #[serde(untagged)]
    Other(String),
}
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum ListParamsOrder {
    #[serde(rename = "ascending")]
    Ascending,
    #[serde(rename = "descending")]
    Descending,
    #[serde(untagged)]
    Other(String),
}
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum ListParamsStatusesItem {
    #[serde(rename = "SUCCESSFUL")]
    Successful,
    #[serde(rename = "CANCELLED")]
    Cancelled,
    #[serde(rename = "FAILED")]
    Failed,
    #[serde(rename = "REFUNDED")]
    Refunded,
    #[serde(rename = "CHARGE_BACK")]
    ChargeBack,
    #[serde(untagged)]
    Other(String),
}
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum ListParamsTypesItem {
    #[serde(rename = "PAYMENT")]
    Payment,
    #[serde(rename = "REFUND")]
    Refund,
    #[serde(rename = "CHARGE_BACK")]
    ChargeBack,
    #[serde(untagged)]
    Other(String),
}
/// Optional amount for partial refunds.
#[derive(
    Debug,
    Clone,
    Default,
    PartialEq,
    serde::Serialize,
    serde::Deserialize,
    typed_builder::TypedBuilder,
)]
#[builder(doc)]
pub struct RefundRequest {
    /// Amount to refund in minor units of the transaction's currency, for example `500` for EUR 5.00. It must be greater than zero and cannot exceed the amount eligible for a refund. Eligibility depends on the transaction and country/currency rules. If omitted, the system requests a full refund.
    ///
    /// Example: `500`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(strip_option, doc = "Sets [`amount`](RefundRequest::amount).")
    )]
    pub amount: Option<i64>,
}
/// The transaction was refunded in full or partially based on the request.
pub type RefundResponse = serde_json::Value;
#[derive(
    Debug,
    Clone,
    Default,
    PartialEq,
    serde::Serialize,
    serde::Deserialize,
    typed_builder::TypedBuilder,
)]
#[builder(doc)]
pub struct GetParams {
    /// Retrieves the transaction resource with the specified transaction ID (the `id` parameter in the transaction resource).
    ///
    /// Example: `410fc44a-5956-44e1-b5cc-19c6f8d727a4`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(strip_option, into, doc = "Sets [`id`](GetParams::id).")
    )]
    pub id: Option<String>,
    /// Retrieves the transaction resource with the specified transaction code.
    ///
    /// Example: `TEENSK4W2K`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(
            strip_option,
            into,
            doc = "Sets [`transaction_code`](GetParams::transaction_code)."
        )
    )]
    pub transaction_code: Option<String>,
    /// External transaction identifier supplied by the client.
    ///
    /// Example: `J13253253x1`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(
            strip_option,
            into,
            doc = "Sets [`foreign_transaction_id`](GetParams::foreign_transaction_id)."
        )
    )]
    pub foreign_transaction_id: Option<String>,
    /// Client-supplied identifier of the transaction.
    ///
    /// Example: `urn:sumup:pos:sale:MNKKNGST:1D4E3B2D-111D-48D7-9AF0-832DAEF63DD7;2`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(
            strip_option,
            into,
            doc = "Sets [`client_transaction_id`](GetParams::client_transaction_id)."
        )
    )]
    pub client_transaction_id: Option<String>,
}
#[derive(
    Debug,
    Clone,
    Default,
    PartialEq,
    serde::Serialize,
    serde::Deserialize,
    typed_builder::TypedBuilder,
)]
#[builder(doc)]
pub struct ListParams {
    /// Retrieves the transaction resource with the specified transaction code.
    ///
    /// Example: `TEENSK4W2K`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(
            strip_option,
            into,
            doc = "Sets [`transaction_code`](ListParams::transaction_code)."
        )
    )]
    pub transaction_code: Option<String>,
    /// Sort direction for the transaction history. Use `ascending` or `descending`; the default is `ascending`.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(strip_option, doc = "Sets [`order`](ListParams::order).")
    )]
    pub order: Option<ListParamsOrder>,
    /// Maximum number of transactions per page. Must be a positive integer. Defaults to `10` when omitted; a page can contain fewer results.
    ///
    /// Example: `10`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(strip_option, doc = "Sets [`limit`](ListParams::limit).")
    )]
    pub limit: Option<i64>,
    /// Filters transactions by user email. For multiple values, repeat the query parameter, for example `users[]=first@example.com&users[]=second@example.com`.
    #[serde(rename = "users[]")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(strip_option, doc = "Sets [`users`](ListParams::users).")
    )]
    pub users: Option<Vec<String>>,
    /// Filters transactions by the listed final statuses. For multiple values, repeat the query parameter, for example `statuses[]=SUCCESSFUL&statuses[]=REFUNDED`.
    #[serde(rename = "statuses[]")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(strip_option, doc = "Sets [`statuses`](ListParams::statuses).")
    )]
    pub statuses: Option<Vec<ListParamsStatusesItem>>,
    /// Filters the returned results by the specified list of payment types used for the transactions.
    #[serde(rename = "payment_types[]")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(
            strip_option,
            doc = "Sets [`payment_types`](ListParams::payment_types)."
        )
    )]
    pub payment_types: Option<Vec<PaymentType>>,
    /// Filters the returned results by the specified list of entry modes.
    #[serde(rename = "entry_modes[]")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(strip_option, doc = "Sets [`entry_modes`](ListParams::entry_modes).")
    )]
    pub entry_modes: Option<Vec<EntryMode>>,
    /// Filters the returned results by the specified list of transaction types.
    #[serde(rename = "types[]")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(strip_option, doc = "Sets [`types`](ListParams::types).")
    )]
    pub types: Option<Vec<ListParamsTypesItem>>,
    /// Filters the results by the latest modification time of resources and returns only transactions that are modified *at or after* the specified timestamp (in [ISO8601](https://en.wikipedia.org/wiki/ISO_8601) format).
    ///
    /// Example: `2019-08-28T09:00:00Z`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(
            strip_option,
            doc = "Sets [`changes_since`](ListParams::changes_since)."
        )
    )]
    pub changes_since: Option<crate::datetime::DateTime>,
    /// Filters the results by the creation time of resources and returns only transactions that are created *before* the specified timestamp (in [ISO8601](https://en.wikipedia.org/wiki/ISO_8601) format).
    ///
    /// Example: `2019-08-29T09:00:00Z`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(strip_option, doc = "Sets [`newest_time`](ListParams::newest_time).")
    )]
    pub newest_time: Option<crate::datetime::DateTime>,
    /// Pagination reference that returns results before the specified reference. Use the value from a returned pagination link rather than constructing it yourself. This parameter takes precedence over `newest_time` when both are provided.
    ///
    /// Example: `090df9bf-93b7-40f1-8181-fbdb236568a1`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(
            strip_option,
            into,
            doc = "Sets [`newest_ref`](ListParams::newest_ref)."
        )
    )]
    pub newest_ref: Option<String>,
    /// Filters the results by the creation time of resources and returns only transactions that are created *at or after* the specified timestamp (in [ISO8601](https://en.wikipedia.org/wiki/ISO_8601) format).
    ///
    /// Example: `2019-08-28T09:00:00Z`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(strip_option, doc = "Sets [`oldest_time`](ListParams::oldest_time).")
    )]
    pub oldest_time: Option<crate::datetime::DateTime>,
    /// Pagination reference that returns results after the specified reference. Use the value from a returned pagination link rather than constructing it yourself. This parameter takes precedence over `oldest_time` when both are provided.
    ///
    /// Example: `090df9bf-93b7-40f1-8181-fbdb236568a1`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(
            strip_option,
            into,
            doc = "Sets [`oldest_ref`](ListParams::oldest_ref)."
        )
    )]
    pub oldest_ref: Option<String>,
}
/// Returns a page of transaction history items.
#[derive(
    Debug,
    Clone,
    Default,
    PartialEq,
    serde::Serialize,
    serde::Deserialize,
    typed_builder::TypedBuilder,
)]
#[builder(doc)]
pub struct ListResponse {
    /// Transactions in the current result page.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(strip_option, doc = "Sets [`items`](ListResponse::items).")
    )]
    pub items: Option<Vec<TransactionHistory>>,
    /// Pagination links for navigating the transaction history.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(
        default,
        setter(strip_option, doc = "Sets [`links`](ListResponse::links).")
    )]
    pub links: Option<Vec<TransactionsHistoryLink>>,
}
use crate::client::Client;
#[derive(Debug, PartialEq)]
pub enum RefundErrorBody {
    BadRequest(Problem),
    Forbidden(Problem),
    NotFound(Problem),
    Conflict(Problem),
    UnprocessableEntity(Problem),
}
impl crate::error::ProblemDetails for RefundErrorBody {
    fn problem(&self) -> Option<&crate::resources::common::Problem> {
        match self {
            Self::BadRequest(problem) => Some(problem),
            Self::Forbidden(problem) => Some(problem),
            Self::NotFound(problem) => Some(problem),
            Self::Conflict(problem) => Some(problem),
            Self::UnprocessableEntity(problem) => Some(problem),
        }
    }
}
#[derive(Debug, PartialEq)]
pub enum GetErrorBody {
    Unauthorized(Problem),
    NotFound(Error),
}
impl crate::error::ProblemDetails for GetErrorBody {
    fn problem(&self) -> Option<&crate::resources::common::Problem> {
        match self {
            Self::Unauthorized(problem) => Some(problem),
            _ => None,
        }
    }
}
#[derive(Debug, PartialEq)]
pub enum ListErrorBody {
    BadRequest(Error),
    Unauthorized(Problem),
}
impl crate::error::ProblemDetails for ListErrorBody {
    fn problem(&self) -> Option<&crate::resources::common::Problem> {
        match self {
            Self::Unauthorized(problem) => Some(problem),
            _ => None,
        }
    }
}
/// Client for the Transactions API endpoints.
#[derive(Debug)]
pub struct TransactionsClient<'a> {
    client: &'a Client,
}
impl<'a> TransactionsClient<'a> {
    pub(crate) fn new(client: &'a Client) -> Self {
        Self { client }
    }
    /// Returns a reference to the underlying client.
    pub fn client(&self) -> &Client {
        self.client
    }
    /// Refund a transaction
    ///
    /// Refunds a transaction identified by its SumUp transaction ID. Omit the request body to request a full refund, or provide `amount` for a partial refund in the transaction's currency.
    ///
    /// Retrieve the transaction afterwards to inspect its refunded amount and refund events. The transaction must be eligible for a refund; see the error responses for invalid amounts, permissions, and processing failures.
    ///
    /// Responses:
    /// - 201: The transaction was refunded in full or partially based on the request.
    /// - 400: The refund request is invalid.
    /// - 403: The request is authenticated but not permitted for this operation.
    /// - 404: The requested transaction does not exist or does not belong to the merchant.
    /// - 409: The transaction cannot be refunded due to business constraints.
    /// - 422: The refund could not be processed by the payment processor.
    pub async fn refund(
        &self,
        merchant_code: impl AsRef<str>,
        transaction_id: impl AsRef<str>,
        body: Option<RefundRequest>,
    ) -> crate::error::SdkResult<RefundResponse, RefundErrorBody> {
        let path = format!(
            "/v1.0/merchants/{}/payments/{}/refunds",
            merchant_code.as_ref(),
            transaction_id.as_ref()
        );
        let url = format!("{}{}", self.client.base_url(), path);
        let mut request = self
            .client
            .http_client()
            .post(&url)
            .header("User-Agent", crate::version::user_agent())
            .timeout(self.client.timeout());
        if let Some(authorization) = self.client.authorization() {
            request = request.header("Authorization", format!("Bearer {}", authorization));
        }
        for (header_name, header_value) in self.client.runtime_headers() {
            request = request.header(*header_name, header_value);
        }
        if let Some(body) = body {
            request = request.json(&body);
        }
        let response = request.send().await?;
        self.client
            .report_deprecation("RefundTransaction", response.headers());
        let status = response.status();
        match status {
            reqwest::StatusCode::CREATED => {
                let data: RefundResponse = response.json().await?;
                Ok(data)
            }
            reqwest::StatusCode::BAD_REQUEST => {
                Err(crate::error::SdkError::from_response(response, |raw| {
                    serde_json::from_slice::<Problem>(raw).map(RefundErrorBody::BadRequest)
                })
                .await)
            }
            reqwest::StatusCode::FORBIDDEN => {
                Err(crate::error::SdkError::from_response(response, |raw| {
                    serde_json::from_slice::<Problem>(raw).map(RefundErrorBody::Forbidden)
                })
                .await)
            }
            reqwest::StatusCode::NOT_FOUND => {
                Err(crate::error::SdkError::from_response(response, |raw| {
                    serde_json::from_slice::<Problem>(raw).map(RefundErrorBody::NotFound)
                })
                .await)
            }
            reqwest::StatusCode::CONFLICT => {
                Err(crate::error::SdkError::from_response(response, |raw| {
                    serde_json::from_slice::<Problem>(raw).map(RefundErrorBody::Conflict)
                })
                .await)
            }
            reqwest::StatusCode::UNPROCESSABLE_ENTITY => {
                Err(crate::error::SdkError::from_response(response, |raw| {
                    serde_json::from_slice::<Problem>(raw).map(RefundErrorBody::UnprocessableEntity)
                })
                .await)
            }
            _ => Err(crate::error::SdkError::unexpected_response(response).await),
        }
    }
    /// Retrieve a transaction
    ///
    /// Retrieves the full details of an identified transaction. The transaction resource is identified by a query parameter and *one* of following parameters is required:
    /// - `id`
    /// - `transaction_code`
    /// - `foreign_transaction_id`
    /// - `client_transaction_id`
    ///
    /// Responses:
    /// - 200: Returns the requested transaction resource.
    /// - 401: The request is not authorized.
    /// - 404: The requested resource does not exist.
    pub async fn get(
        &self,
        merchant_code: impl AsRef<str>,
        params: GetParams,
    ) -> crate::error::SdkResult<TransactionFull, GetErrorBody> {
        let path = format!("/v2.1/merchants/{}/transactions", merchant_code.as_ref());
        let url = format!("{}{}", self.client.base_url(), path);
        let mut request = self
            .client
            .http_client()
            .get(&url)
            .header("User-Agent", crate::version::user_agent())
            .timeout(self.client.timeout());
        if let Some(authorization) = self.client.authorization() {
            request = request.header("Authorization", format!("Bearer {}", authorization));
        }
        for (header_name, header_value) in self.client.runtime_headers() {
            request = request.header(*header_name, header_value);
        }
        if let Some(ref value) = params.id {
            request = request.query(&[("id", value)]);
        }
        if let Some(ref value) = params.transaction_code {
            request = request.query(&[("transaction_code", value)]);
        }
        if let Some(ref value) = params.foreign_transaction_id {
            request = request.query(&[("foreign_transaction_id", value)]);
        }
        if let Some(ref value) = params.client_transaction_id {
            request = request.query(&[("client_transaction_id", value)]);
        }
        let response = request.send().await?;
        self.client
            .report_deprecation("GetTransactionV2.1", response.headers());
        let status = response.status();
        match status {
            reqwest::StatusCode::OK => {
                let data: TransactionFull = response.json().await?;
                Ok(data)
            }
            reqwest::StatusCode::UNAUTHORIZED => {
                Err(crate::error::SdkError::from_response(response, |raw| {
                    serde_json::from_slice::<Problem>(raw).map(GetErrorBody::Unauthorized)
                })
                .await)
            }
            reqwest::StatusCode::NOT_FOUND => {
                Err(crate::error::SdkError::from_response(response, |raw| {
                    serde_json::from_slice::<Error>(raw).map(GetErrorBody::NotFound)
                })
                .await)
            }
            _ => Err(crate::error::SdkError::unexpected_response(response).await),
        }
    }
    /// List transactions
    ///
    /// Lists transaction history for the merchant, with optional filters for payment type, status, and date range. The response contains the current page in `items` and pagination query strings in `links`.
    ///
    /// To request another page, use the query string from the relevant link's `href` with this history endpoint. Use `changes_since` when retrieving transactions modified since a previous synchronization, including transactions created earlier whose status has changed.
    ///
    /// Responses:
    /// - 200: Returns a page of transaction history items.
    /// - 400: The request is invalid for the submitted query parameters.
    /// - 401: The request is not authorized.
    pub async fn list(
        &self,
        merchant_code: impl AsRef<str>,
        params: ListParams,
    ) -> crate::error::SdkResult<ListResponse, ListErrorBody> {
        let path = format!(
            "/v2.1/merchants/{}/transactions/history",
            merchant_code.as_ref()
        );
        let url = format!("{}{}", self.client.base_url(), path);
        let mut request = self
            .client
            .http_client()
            .get(&url)
            .header("User-Agent", crate::version::user_agent())
            .timeout(self.client.timeout());
        if let Some(authorization) = self.client.authorization() {
            request = request.header("Authorization", format!("Bearer {}", authorization));
        }
        for (header_name, header_value) in self.client.runtime_headers() {
            request = request.header(*header_name, header_value);
        }
        if let Some(ref value) = params.transaction_code {
            request = request.query(&[("transaction_code", value)]);
        }
        if let Some(ref value) = params.order {
            request = request.query(&[("order", value)]);
        }
        if let Some(ref value) = params.limit {
            request = request.query(&[("limit", value)]);
        }
        if let Some(ref value) = params.users {
            request = request.query(&[("users[]", value)]);
        }
        if let Some(ref value) = params.statuses {
            request = request.query(&[("statuses[]", value)]);
        }
        if let Some(ref value) = params.payment_types {
            request = request.query(&[("payment_types[]", value)]);
        }
        if let Some(ref value) = params.entry_modes {
            request = request.query(&[("entry_modes[]", value)]);
        }
        if let Some(ref value) = params.types {
            request = request.query(&[("types[]", value)]);
        }
        if let Some(ref value) = params.changes_since {
            request = request.query(&[("changes_since", value)]);
        }
        if let Some(ref value) = params.newest_time {
            request = request.query(&[("newest_time", value)]);
        }
        if let Some(ref value) = params.newest_ref {
            request = request.query(&[("newest_ref", value)]);
        }
        if let Some(ref value) = params.oldest_time {
            request = request.query(&[("oldest_time", value)]);
        }
        if let Some(ref value) = params.oldest_ref {
            request = request.query(&[("oldest_ref", value)]);
        }
        let response = request.send().await?;
        self.client
            .report_deprecation("ListTransactionsV2.1", response.headers());
        let status = response.status();
        match status {
            reqwest::StatusCode::OK => {
                let data: ListResponse = response.json().await?;
                Ok(data)
            }
            reqwest::StatusCode::BAD_REQUEST => {
                Err(crate::error::SdkError::from_response(response, |raw| {
                    serde_json::from_slice::<Error>(raw).map(ListErrorBody::BadRequest)
                })
                .await)
            }
            reqwest::StatusCode::UNAUTHORIZED => {
                Err(crate::error::SdkError::from_response(response, |raw| {
                    serde_json::from_slice::<Problem>(raw).map(ListErrorBody::Unauthorized)
                })
                .await)
            }
            _ => Err(crate::error::SdkError::unexpected_response(response).await),
        }
    }
}
