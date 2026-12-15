use serde::{Deserialize, Deserializer, Serialize};
use std::fmt;

// ---------------------------------------------------------------------------
// String-constant modules (kept for compatibility; prefer the typed enums below)
// ---------------------------------------------------------------------------

pub mod order_action {
    pub const BUY: &str = "ORDER_ACTION_BUY";
    pub const SELL: &str = "ORDER_ACTION_SELL";
}

pub mod order_type {
    pub const LIMIT: &str = "ORDER_TYPE_LIMIT";
}

pub mod tif {
    pub const GTC: &str = "TIME_IN_FORCE_GOOD_TILL_CANCEL";
    pub const GTD: &str = "TIME_IN_FORCE_GOOD_TILL_DATE";
    pub const FAK: &str = "TIME_IN_FORCE_IMMEDIATE_OR_CANCEL";
    pub const FOK: &str = "TIME_IN_FORCE_FILL_OR_KILL";
}

pub mod outcome {
    pub const LONG: &str = "LONG";
    pub const SHORT: &str = "SHORT";
}

// ---------------------------------------------------------------------------
// Typed enums (preferred over the string-constant modules above)
// ---------------------------------------------------------------------------

/// Whether this order is a buy or a sell.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum OrderAction {
    #[serde(rename = "ORDER_ACTION_BUY")]
    Buy,
    #[serde(rename = "ORDER_ACTION_SELL")]
    Sell,
}

impl fmt::Display for OrderAction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Buy => f.write_str("ORDER_ACTION_BUY"),
            Self::Sell => f.write_str("ORDER_ACTION_SELL"),
        }
    }
}

/// Outcome side — long (yes) or short (no).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum OrderSide {
    #[serde(rename = "LONG")]
    Long,
    #[serde(rename = "SHORT")]
    Short,
}

impl fmt::Display for OrderSide {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Long => f.write_str("LONG"),
            Self::Short => f.write_str("SHORT"),
        }
    }
}

/// Order execution type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum OrderType {
    #[serde(rename = "ORDER_TYPE_LIMIT")]
    Limit,
}

impl fmt::Display for OrderType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ORDER_TYPE_LIMIT")
    }
}

/// Time-in-force policy for an order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum TimeInForce {
    /// Good-till-cancel — stays open until filled or explicitly cancelled.
    #[serde(rename = "TIME_IN_FORCE_GOOD_TILL_CANCEL")]
    GoodTillCancel,
    /// Good-till-date — expires at a specified timestamp.
    #[serde(rename = "TIME_IN_FORCE_GOOD_TILL_DATE")]
    GoodTillDate,
    /// Immediate-or-cancel (fill-and-kill) — any unfilled portion is cancelled.
    #[serde(rename = "TIME_IN_FORCE_IMMEDIATE_OR_CANCEL")]
    ImmediateOrCancel,
    /// Fill-or-kill — must be filled entirely or cancelled entirely.
    #[serde(rename = "TIME_IN_FORCE_FILL_OR_KILL")]
    FillOrKill,
}

impl fmt::Display for TimeInForce {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::GoodTillCancel => "TIME_IN_FORCE_GOOD_TILL_CANCEL",
            Self::GoodTillDate => "TIME_IN_FORCE_GOOD_TILL_DATE",
            Self::ImmediateOrCancel => "TIME_IN_FORCE_IMMEDIATE_OR_CANCEL",
            Self::FillOrKill => "TIME_IN_FORCE_FILL_OR_KILL",
        };
        f.write_str(s)
    }
}

/// Known market status values.
///
/// [`UsMarket::status`] is kept as a raw `String` so no information is lost when
/// the API introduces a status this SDK does not model yet. Use
/// [`UsMarket::parsed_status`] to get this typed view of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[non_exhaustive]
pub enum MarketStatus {
    Open,
    Closed,
    Resolved,
    /// Catch-all for any status string not yet modelled here.
    #[serde(other)]
    Unknown,
}

impl MarketStatus {
    /// Parse a raw status string, case-insensitively.
    ///
    /// Anything unrecognised maps to [`MarketStatus::Unknown`] rather than
    /// failing, so a new server-side status can never break a client.
    pub fn from_api_str(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "open" => Self::Open,
            "closed" => Self::Closed,
            "resolved" => Self::Resolved,
            _ => Self::Unknown,
        }
    }
}

impl std::str::FromStr for MarketStatus {
    type Err = std::convert::Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self::from_api_str(s))
    }
}

// ---------------------------------------------------------------------------
// REST response/request types
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Deserialize)]
pub struct HealthResponse {
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub timestamp: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct MarketsResponse {
    #[serde(default)]
    pub markets: Vec<UsMarket>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct UsMarket {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub slug: String,
    #[serde(default)]
    pub question: String,
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub category: String,
    #[serde(default, rename = "startDate")]
    pub start_date: String,
    #[serde(default, rename = "endDate")]
    pub end_date: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub active: bool,
    #[serde(default)]
    pub closed: bool,
    #[serde(default, rename = "marketType")]
    pub market_type: String,
    #[serde(default, rename = "marketSides")]
    pub market_sides: Vec<MarketSide>,
    #[serde(default)]
    pub instruments: Vec<serde_json::Value>,
    /// Outcome names, e.g. `["Titans", "Chargers"]`.
    ///
    /// The gateway sends this as a JSON-encoded *string* rather than an array,
    /// so it is decoded on the way in; a plain array is accepted too.
    #[serde(default, deserialize_with = "json_encoded_array")]
    pub outcomes: Vec<String>,
    /// Prices matching [`Self::outcomes`] positionally, as decimal strings.
    ///
    /// Encoded the same way as `outcomes`.
    #[serde(
        default,
        rename = "outcomePrices",
        deserialize_with = "json_encoded_array"
    )]
    pub outcome_prices: Vec<String>,
    /// The market's taker fee coefficient Θ, from the gateway's `feeCoefficient`.
    ///
    /// Polymarket US charges `Θ × contracts × p × (1 − p)` on every taker fill
    /// (docs.polymarket.us/fees: Θ = 0.06 exchange-wide since 2026-07-01, a
    /// maker rebate of −0.0125 paid per fill). The gateway publishes it on every
    /// market record, and this crate used to drop it on deserialization — so a
    /// consumer pricing an entry against the fee had nothing to read and, in
    /// at least one case, assumed the venue was free.
    ///
    /// `None` when the gateway sent no coefficient (absent or `null`). A
    /// missing figure is deliberately NOT zero: zero is a real value meaning a
    /// free market, and a consumer must fall back to the published schedule
    /// rather than to "no fee". A number is accepted as either a JSON number or
    /// a numeric string, since this gateway sends the same quantity both ways
    /// (`volume` / `volumeNum`); anything else is an error rather than a
    /// silent `None`.
    #[serde(
        default,
        rename = "feeCoefficient",
        deserialize_with = "optional_number"
    )]
    pub fee_coefficient: Option<f64>,
}

impl UsMarket {
    /// [`Self::status`] as a typed value. Unrecognised statuses become
    /// [`MarketStatus::Unknown`]; the raw string remains available on the field.
    pub fn parsed_status(&self) -> MarketStatus {
        MarketStatus::from_api_str(&self.status)
    }
}

/// Deserialize a field the gateway double-encodes: an array delivered as a
/// string whose *contents* are JSON.
///
/// `outcomes` arrives as `"[\"Titans\",\"Chargers\"]"` — note the outer
/// quotes — not as `["Titans", "Chargers"]`. Declaring the field as a sequence
/// therefore fails the whole response with `invalid type: string ..., expected
/// a sequence`, which is what broke `markets().list()` against live data.
///
/// A plain array is accepted too, so this keeps working if the gateway stops
/// double-encoding. Non-string elements are rendered rather than rejected,
/// since a price is equally plausible as `"0.55"` or `0.55` and neither is
/// worth failing an entire market listing over.
fn json_encoded_array<'de, D>(deserializer: D) -> Result<Vec<String>, D::Error>
where
    D: Deserializer<'de>,
{
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Encoding {
        Array(Vec<serde_json::Value>),
        Encoded(String),
    }

    let items = match Option::<Encoding>::deserialize(deserializer)? {
        None => return Ok(Vec::new()),
        Some(Encoding::Array(items)) => items,
        Some(Encoding::Encoded(raw)) => {
            let trimmed = raw.trim();
            if trimmed.is_empty() {
                return Ok(Vec::new());
            }
            serde_json::from_str(trimmed).map_err(serde::de::Error::custom)?
        }
    };

    Ok(items.into_iter().map(render_scalar).collect())
}

/// A string element as itself, anything else as its JSON rendering — so `1`
/// becomes `"1"` rather than `"\"1\""`.
fn render_scalar(value: serde_json::Value) -> String {
    match value {
        serde_json::Value::String(text) => text,
        other => other.to_string(),
    }
}

/// Deserialize a number the gateway may send as a JSON number, a numeric
/// string, `null`, or not at all.
///
/// Absent and `null` both become `None`; a number or a string that parses as
/// one becomes `Some`. A string that does not parse — or any other JSON type —
/// is an error, for the same reason [`json_encoded_array`] rejects a malformed
/// encoding: a value the gateway sent and this crate could not read must not
/// quietly turn into "not sent".
fn optional_number<'de, D>(deserializer: D) -> Result<Option<f64>, D::Error>
where
    D: Deserializer<'de>,
{
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Number {
        Float(f64),
        Text(String),
    }

    match Option::<Number>::deserialize(deserializer)? {
        None => Ok(None),
        Some(Number::Float(value)) => Ok(Some(value)),
        Some(Number::Text(raw)) => {
            let trimmed = raw.trim();
            if trimmed.is_empty() {
                return Ok(None);
            }
            trimmed
                .parse::<f64>()
                .map(Some)
                .map_err(|err| serde::de::Error::custom(format!("not a number: {raw:?} ({err})")))
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct MarketSide {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub identifier: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub price: String,
    #[serde(default)]
    pub long: bool,
    #[serde(default, rename = "marketSideType")]
    pub market_side_type: String,
    #[serde(default)]
    pub team: Option<serde_json::Value>,
    #[serde(default)]
    pub player: Option<serde_json::Value>,
    #[serde(flatten)]
    pub extra: std::collections::HashMap<String, serde_json::Value>,
}

/// Body of `POST /v1/orders` (the documented `CreateOrderRequest`).
///
/// The wire form here was checked against the live API on 2026-12-15 (an order
/// placed, read back and canceled).
///
/// The side travels as a single [`OrderIntent`], which names both the action
/// and the outcome; [`OrderIntent::new`] builds one from the two halves. The
/// price is always the YES price; see [`Self::price`].
#[derive(Debug, Clone, Serialize)]
pub struct PlaceOrderRequest {
    /// The market's slug.
    #[serde(rename = "marketSlug")]
    pub market_slug: String,
    pub intent: OrderIntent,
    #[serde(rename = "type")]
    pub order_type: OrderType,
    /// Limit price per contract, **always on the YES side**, for NO orders too:
    /// to buy NO at $0.40, send `0.60` with [`OrderIntent::BuyShort`] (the
    /// venue keeps one YES book; buying NO is selling YES). Checked live: a
    /// `BuyShort` at `0.99` rested as a YES offer above a 0.97 bid.
    pub price: Money,
    /// Contracts. Fractional only on markets whose minimum trade size is below 1.
    pub quantity: f64,
    pub tif: TimeInForce,
    /// Maker-only: the gateway rejects the order if it would match on arrival.
    /// Sent as `participateDontInitiate`.
    #[serde(
        rename = "participateDontInitiate",
        skip_serializing_if = "std::ops::Not::not"
    )]
    pub post_only: bool,
    /// Expiry for [`TimeInForce::GoodTillDate`]. Sent as `goodTillTime`; the
    /// documented type is a string, without a stated format.
    #[serde(rename = "goodTillTime", skip_serializing_if = "Option::is_none")]
    pub good_till_time: Option<String>,
    /// Ask the gateway to wait for the order's first executions and return them
    /// in [`PlaceOrderResponse::executions`]. Documented, not yet exercised
    /// against the live API by this crate.
    #[serde(
        rename = "synchronousExecution",
        skip_serializing_if = "std::ops::Not::not"
    )]
    pub synchronous_execution: bool,
}

impl PlaceOrderRequest {
    /// A limit order with no optional flags set.
    pub fn limit(
        market_slug: impl Into<String>,
        intent: OrderIntent,
        price: impl Into<String>,
        quantity: f64,
        tif: TimeInForce,
    ) -> Self {
        Self {
            market_slug: market_slug.into(),
            intent,
            order_type: OrderType::Limit,
            price: Money {
                value: price.into(),
                currency: "USD".to_string(),
            },
            quantity,
            tif,
            post_only: false,
            good_till_time: None,
            synchronous_execution: false,
        }
    }
}

/// A monetary amount: a decimal string plus its currency.
///
/// Kept as a string rather than a float because the API sends it that way and a
/// caller pricing an order wants an exact decimal.
///
/// Both fields default when absent. That matters on the read side: `OpenOrder`
/// carries a `Money` price, and its consumers cancel leftover orders after a
/// restart — a response that fails to parse there leaves real orders working on
/// the venue. Serialization is unaffected, so request bodies still send both.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Money {
    #[serde(default)]
    pub value: String,
    #[serde(default)]
    pub currency: String,
}

/// Reply to `POST /v1/orders` and `POST /v1/order/close-position`.
///
/// The live reply is `{"id": "...", "executions": [], "pending": false}`. It
/// carries no fill quantity: an order's fills are read from
/// [`OrdersClient::retrieve`](crate::resources::OrdersClient::retrieve), from
/// the private order stream, or from `executions` when the request set
/// `synchronous_execution`.
#[derive(Debug, Clone, Deserialize)]
#[non_exhaustive]
pub struct PlaceOrderResponse {
    /// Exchange-assigned order id. Required: an acknowledgement without one is
    /// an error, never an empty id.
    pub id: String,
    /// The order's executions so far, as sent; empty unless
    /// `synchronous_execution` was set. Kept as raw JSON because a synchronous
    /// reply has not been captured, so an execution shaped differently from
    /// the stream's never turns an accepted order into a parse error. Read
    /// them typed with [`PlaceOrderResponse::parsed_executions`].
    #[serde(default)]
    pub executions: Vec<serde_json::Value>,
    /// Sent by the live gateway, not in the documented schema.
    #[serde(default)]
    pub pending: Option<bool>,
}

impl PlaceOrderResponse {
    /// The reply's executions read as [`Execution`]s, one result per entry, so
    /// an entry that does not match the stream's shape is an error for that
    /// entry alone.
    pub fn parsed_executions(&self) -> Vec<Result<Execution, serde_json::Error>> {
        self.executions
            .iter()
            .map(|e| serde_json::from_value(e.clone()))
            .collect()
    }
}

/// What an execution report records.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum ExecutionType {
    #[serde(rename = "EXECUTION_TYPE_NEW")]
    New,
    #[serde(rename = "EXECUTION_TYPE_PARTIAL_FILL")]
    PartialFill,
    #[serde(rename = "EXECUTION_TYPE_FILL")]
    Fill,
    #[serde(rename = "EXECUTION_TYPE_CANCELED")]
    Canceled,
    #[serde(rename = "EXECUTION_TYPE_REPLACE")]
    Replace,
    #[serde(rename = "EXECUTION_TYPE_REJECTED")]
    Rejected,
    #[serde(rename = "EXECUTION_TYPE_EXPIRED")]
    Expired,
    #[serde(rename = "EXECUTION_TYPE_DONE_FOR_DAY")]
    DoneForDay,
    /// A type this crate does not know yet.
    #[serde(other)]
    Unknown,
}

impl ExecutionType {
    /// Whether this report is a trade (partial or full fill).
    pub fn is_fill(self) -> bool {
        matches!(self, Self::PartialFill | Self::Fill)
    }
}

/// One execution report: an order event, carrying the order as of the event.
///
/// The shape of `orderSubscriptionUpdate.execution` on the private stream and
/// of [`PlaceOrderResponse::executions`]. Shaped from captured stream messages
/// (2026-12-15, `tests/fixtures/stream_order_*.json`). Every report carries
/// `orderRejectReason` (`ORD_REJECT_REASON_EXCHANGE_OPTION` on accepted
/// orders too), so a rejection is read from `execution_type`, not from it.
#[derive(Debug, Clone, Deserialize)]
#[non_exhaustive]
pub struct Execution {
    #[serde(default)]
    pub id: String,
    #[serde(rename = "type")]
    pub execution_type: ExecutionType,
    /// The order as of this event: state, cumulative and remaining quantities.
    pub order: Order,
    /// Contracts traded by this report; zero unless it is a fill. Fractional
    /// fills occur (a 1-contract order has filled as 0.1 then 0.9).
    #[serde(default, rename = "lastShares", deserialize_with = "optional_number")]
    pub last_shares: Option<f64>,
    /// Price of this fill, on the YES side like every order price: a NO buy
    /// at $0.03 fills at `0.97`.
    #[serde(default, rename = "lastPx")]
    pub last_px: Option<Money>,
    #[serde(default, rename = "tradeId")]
    pub trade_id: Option<String>,
    /// Whether this side took liquidity.
    #[serde(default)]
    pub aggressor: Option<bool>,
    #[serde(default, rename = "commissionNotionalCollected")]
    pub commission_notional_collected: Option<Money>,
    #[serde(default, rename = "transactTime")]
    pub transact_time: Option<String>,
    #[serde(default)]
    pub text: Option<String>,
}

/// `positionSubscription` on the private stream: one holding before and after
/// a change (`None` before the first trade in a market).
#[derive(Debug, Clone, Deserialize)]
#[non_exhaustive]
pub struct PositionChange {
    #[serde(default, rename = "beforePosition")]
    pub before_position: Option<UsPosition>,
    #[serde(default, rename = "afterPosition")]
    pub after_position: Option<UsPosition>,
    /// e.g. `LEDGER_ENTRY_TYPE_ORDER_EXECUTION`.
    #[serde(default, rename = "entryType")]
    pub entry_type: Option<String>,
    #[serde(default, rename = "tradeId")]
    pub trade_id: Option<String>,
    #[serde(default, rename = "updateTime")]
    pub update_time: Option<String>,
}

/// Body of `POST /v1/orders/batched` (1 to 20 orders).
///
/// Not atomic: the documented request has no such flag, and each order's
/// outcome arrives on the private order stream, not in the reply.
#[derive(Debug, Clone, Serialize)]
pub struct BatchedOrderRequest {
    pub orders: Vec<PlaceOrderRequest>,
}

/// Reply to `POST /v1/orders/batched`: the created ids, in request order.
#[derive(Debug, Clone, Deserialize)]
#[non_exhaustive]
pub struct BatchedOrderResponse {
    #[serde(default, rename = "createdOrderIds")]
    pub created_order_ids: Vec<String>,
}

/// Reply to `GET /v1/portfolio/positions`: one page of holdings, keyed by
/// market slug. Shaped from captured responses (2026-12-15,
/// `tests/fixtures/positions_long_and_short.json`).
#[derive(Debug, Clone, Deserialize)]
#[non_exhaustive]
pub struct PortfolioPositionsResponse {
    /// Holdings by market slug.
    #[serde(default)]
    pub positions: std::collections::HashMap<String, UsPosition>,
    /// Cursor for the next page; empty on the last one.
    #[serde(default, rename = "nextCursor")]
    pub next_cursor: String,
    #[serde(default)]
    pub eof: bool,
}

/// One holding in a market.
///
/// The venue keeps a single YES book per market, so a holding is one signed
/// quantity: positive is YES (long), negative is NO (short). Read from
/// `netPositionDecimal`, falling back to `netPosition`; one of them is
/// required, so a holding whose size cannot be read is an error, never a zero.
#[derive(Debug, Clone, Deserialize)]
#[serde(try_from = "RawUsPosition")]
#[non_exhaustive]
pub struct UsPosition {
    /// Signed contracts: positive long (YES), negative short (NO).
    pub net_position: f64,
    /// Total cost of the holding.
    pub cost: Option<Money>,
    /// Average entry price in the held outcome's own terms: a NO holding's
    /// price is the NO price (unlike order prices, which are always YES).
    pub avg_px: Option<Money>,
    /// Realized profit or loss.
    pub realized: Option<Money>,
    /// Current value of the holding.
    pub cash_value: Option<Money>,
    /// Contracts available to sell, signed like `net_position`.
    pub qty_available: Option<f64>,
    pub expired: bool,
    pub update_time: Option<String>,
    /// The venue's id, of the form `{account}:LONG|SHORT:{slug}`.
    pub position_id: Option<String>,
    /// `marketMetadata`: slug, title, outcome, event.
    pub market_metadata: Option<serde_json::Value>,
}

impl UsPosition {
    /// Which outcome is held, or `None` for a flat position.
    pub fn outcome_side(&self) -> Option<OutcomeSide> {
        if self.net_position > 0.0 {
            Some(OutcomeSide::Yes)
        } else if self.net_position < 0.0 {
            Some(OutcomeSide::No)
        } else {
            None
        }
    }

    /// Contracts held, whichever outcome.
    pub fn contracts(&self) -> f64 {
        self.net_position.abs()
    }

    /// The market's slug from `marketMetadata`, when sent.
    pub fn market_slug(&self) -> Option<&str> {
        self.market_metadata.as_ref()?.get("slug")?.as_str()
    }
}

#[derive(Deserialize)]
struct RawUsPosition {
    #[serde(
        default,
        rename = "netPositionDecimal",
        deserialize_with = "optional_number"
    )]
    net_position_decimal: Option<f64>,
    #[serde(default, rename = "netPosition", deserialize_with = "optional_number")]
    net_position: Option<f64>,
    #[serde(default)]
    cost: Option<Money>,
    #[serde(default, rename = "avgPx")]
    avg_px: Option<Money>,
    #[serde(default)]
    realized: Option<Money>,
    #[serde(default, rename = "cashValue")]
    cash_value: Option<Money>,
    #[serde(
        default,
        rename = "qtyAvailableDecimal",
        deserialize_with = "optional_number"
    )]
    qty_available_decimal: Option<f64>,
    #[serde(default, rename = "qtyAvailable", deserialize_with = "optional_number")]
    qty_available: Option<f64>,
    #[serde(default)]
    expired: bool,
    #[serde(default, rename = "updateTime")]
    update_time: Option<String>,
    #[serde(default, rename = "positionId")]
    position_id: Option<String>,
    #[serde(default, rename = "marketMetadata")]
    market_metadata: Option<serde_json::Value>,
}

impl TryFrom<RawUsPosition> for UsPosition {
    type Error = String;
    fn try_from(raw: RawUsPosition) -> Result<Self, Self::Error> {
        let net_position = raw
            .net_position_decimal
            .or(raw.net_position)
            .ok_or("position has neither netPositionDecimal nor netPosition")?;
        Ok(Self {
            net_position,
            cost: raw.cost,
            avg_px: raw.avg_px,
            realized: raw.realized,
            cash_value: raw.cash_value,
            qty_available: raw.qty_available_decimal.or(raw.qty_available),
            expired: raw.expired,
            update_time: raw.update_time,
            position_id: raw.position_id,
            market_metadata: raw.market_metadata,
        })
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct PortfolioActivitiesResponse {
    #[serde(default)]
    pub activities: Vec<serde_json::Value>,
    #[serde(default, rename = "nextCursor")]
    pub next_cursor: Option<String>,
    #[serde(default)]
    pub eof: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AccountBalancesResponse {
    #[serde(default)]
    pub balances: Vec<UserBalance>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct UserBalance {
    #[serde(default, rename = "currentBalance")]
    pub current_balance: f64,
    #[serde(default)]
    pub currency: String,
    #[serde(default, rename = "lastUpdated")]
    pub last_updated: Option<String>,
    #[serde(default, rename = "buyingPower")]
    pub buying_power: f64,
    #[serde(default, rename = "assetNotional")]
    pub asset_notional: Option<f64>,
    #[serde(default, rename = "assetAvailable")]
    pub asset_available: Option<f64>,
    #[serde(default, rename = "pendingCredit")]
    pub pending_credit: Option<f64>,
    #[serde(default, rename = "openOrders")]
    pub open_orders: Option<f64>,
    #[serde(default, rename = "unsettledFunds")]
    pub unsettled_funds: Option<f64>,
    #[serde(default, rename = "marginRequirement")]
    pub margin_requirement: Option<f64>,
    #[serde(default, rename = "balanceReservation")]
    pub balance_reservation: Option<f64>,
}

/// Body of `POST /v1/order/{id}/cancel`. The documented field is the order's
/// market slug, which is how the live gateway was exercised (2026-12-15). The
/// API documents the field as optional.
#[derive(Debug, Clone, Serialize, Default)]
pub struct CancelOrderParams {
    #[serde(rename = "marketSlug", skip_serializing_if = "Option::is_none")]
    pub market_slug: Option<String>,
}

/// Body of `POST /v1/orders/open/cancel`. Empty `slugs` cancels every open order.
#[derive(Debug, Clone, Serialize, Default)]
pub struct CancelAllOrdersParams {
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub slugs: Vec<String>,
}

/// Reply to `POST /v1/orders/open/cancel`: ids accepted for asynchronous
/// cancellation. If the call errors, some cancellations may still have been
/// accepted: read the open orders again rather than assume none were.
#[derive(Debug, Clone, Deserialize)]
#[non_exhaustive]
pub struct CancelAllOrdersResponse {
    #[serde(default, rename = "canceledOrderIds")]
    pub canceled_order_ids: Vec<String>,
}

/// Body of `POST /v1/order/{id}/modify`. Every field is optional; send only
/// what changes.
#[derive(Debug, Clone, Serialize, Default)]
pub struct ModifyOrderRequest {
    #[serde(rename = "marketSlug", skip_serializing_if = "Option::is_none")]
    pub market_slug: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub price: Option<Money>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quantity: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tif: Option<TimeInForce>,
    #[serde(
        rename = "participateDontInitiate",
        skip_serializing_if = "Option::is_none"
    )]
    pub post_only: Option<bool>,
    #[serde(rename = "goodTillTime", skip_serializing_if = "Option::is_none")]
    pub good_till_time: Option<String>,
}

/// Body of `POST /v1/order/preview`: the order to price, wrapped as `request`.
#[derive(Debug, Clone, Serialize)]
pub struct PreviewOrderRequest {
    pub request: PlaceOrderRequest,
}

/// Reply to `POST /v1/order/preview`: the order with the gateway's calculated
/// values. Kept as raw JSON until a live preview has been captured.
#[derive(Debug, Clone, Deserialize)]
#[non_exhaustive]
pub struct PreviewOrderResponse {
    #[serde(default)]
    pub order: serde_json::Value,
}

/// Body of `POST /v1/order/close-position`. Sells every contract held in the
/// market; there is no side, quantity or price.
#[derive(Debug, Clone, Serialize)]
pub struct ClosePositionRequest {
    #[serde(rename = "marketSlug")]
    pub market_slug: String,
    #[serde(
        rename = "synchronousExecution",
        skip_serializing_if = "std::ops::Not::not"
    )]
    pub synchronous_execution: bool,
}

/// Direction of an open order, as reported on its `side` field.
///
/// Distinct from [`OrderAction`] despite meaning the same thing: the open-orders
/// response spells these `ORDER_SIDE_*` while `action` spells them
/// `ORDER_ACTION_*`, so they cannot share a type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum OrderSideDirection {
    #[serde(rename = "ORDER_SIDE_BUY")]
    Buy,
    #[serde(rename = "ORDER_SIDE_SELL")]
    Sell,
    /// Any value this crate does not know. Present so a single unrecognized enum
    /// cannot fail the whole open-orders response — callers use that response to
    /// cancel stale orders, and failing closed there leaves real orders working.
    #[serde(other)]
    Unknown,
}

/// Which outcome of a market an order is against.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum OutcomeSide {
    #[serde(rename = "OUTCOME_SIDE_YES")]
    Yes,
    #[serde(rename = "OUTCOME_SIDE_NO")]
    No,
    #[serde(other)]
    Unknown,
}

/// What an order does to a position.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum OrderIntent {
    #[serde(rename = "ORDER_INTENT_BUY_LONG")]
    BuyLong,
    #[serde(rename = "ORDER_INTENT_SELL_LONG")]
    SellLong,
    #[serde(rename = "ORDER_INTENT_BUY_SHORT")]
    BuyShort,
    #[serde(rename = "ORDER_INTENT_SELL_SHORT")]
    SellShort,
    #[serde(other)]
    Unknown,
}

impl OrderIntent {
    /// The intent for an action on one outcome: buying [`OrderSide::Long`] is
    /// [`OrderIntent::BuyLong`], selling [`OrderSide::Short`] is
    /// [`OrderIntent::SellShort`], and so on.
    pub fn new(action: OrderAction, side: OrderSide) -> Self {
        match (action, side) {
            (OrderAction::Buy, OrderSide::Long) => Self::BuyLong,
            (OrderAction::Sell, OrderSide::Long) => Self::SellLong,
            (OrderAction::Buy, OrderSide::Short) => Self::BuyShort,
            (OrderAction::Sell, OrderSide::Short) => Self::SellShort,
        }
    }
}

/// One resting order, as returned by `GET /v1/orders/open`.
///
/// Modeled from the documented response schema. Every field is `#[serde(default)]`
/// and the unknown-tolerant enums above are used throughout, because the primary
/// consumer of this type cancels leftover orders at startup: a response that fails
/// to parse leaves real orders working on the venue, which is strictly worse than
/// one field arriving as `Unknown`.
///
/// Previously this endpoint was typed as [`PlaceOrderResponse`], which carries only
/// an id, a status and quantities — so the market, side and price were discarded
/// and a caller could not tell which order it was looking at.
#[derive(Debug, Clone, Deserialize)]
#[non_exhaustive]
pub struct OpenOrder {
    /// Exchange-assigned order id, and what `cancel` takes.
    #[serde(default)]
    pub id: String,
    /// Market identifier. Combine with [`Self::outcome_side`] to name a leg.
    #[serde(default, rename = "marketSlug")]
    pub market_slug: String,
    /// Direction on the market's YES book: a NO buy ([`OrderIntent::BuyShort`])
    /// reports `Sell`. For the order's own direction read `intent` or `action`.
    #[serde(default)]
    pub side: Option<OrderSideDirection>,
    #[serde(default, rename = "outcomeSide")]
    pub outcome_side: Option<OutcomeSide>,
    /// Limit price, on the YES side for NO orders too.
    #[serde(default)]
    pub price: Option<Money>,
    /// Original order quantity, in contracts.
    #[serde(default)]
    pub quantity: f64,
    /// Cumulative filled quantity.
    #[serde(default, rename = "cumQuantity")]
    pub cum_quantity: f64,
    /// Remaining unfilled quantity.
    #[serde(default, rename = "leavesQuantity")]
    pub leaves_quantity: f64,
    #[serde(default)]
    pub tif: Option<TimeInForce>,
    #[serde(default)]
    pub intent: Option<OrderIntent>,
    /// Lifecycle state. Left as a string because the documented schema names the
    /// enum without enumerating its values.
    #[serde(default)]
    pub state: String,
    #[serde(default, rename = "createTime")]
    pub create_time: Option<String>,
    #[serde(default, rename = "goodTillTime")]
    pub good_till_time: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct GetOpenOrdersResponse {
    #[serde(default)]
    pub orders: Vec<OpenOrder>,
}

/// An order's lifecycle state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum OrderState {
    #[serde(rename = "ORDER_STATE_NEW")]
    New,
    #[serde(rename = "ORDER_STATE_PARTIALLY_FILLED")]
    PartiallyFilled,
    #[serde(rename = "ORDER_STATE_FILLED")]
    Filled,
    #[serde(rename = "ORDER_STATE_CANCELED")]
    Canceled,
    #[serde(rename = "ORDER_STATE_REPLACED")]
    Replaced,
    #[serde(rename = "ORDER_STATE_REJECTED")]
    Rejected,
    #[serde(rename = "ORDER_STATE_EXPIRED")]
    Expired,
    #[serde(rename = "ORDER_STATE_PENDING_NEW")]
    PendingNew,
    #[serde(rename = "ORDER_STATE_PENDING_REPLACE")]
    PendingReplace,
    #[serde(rename = "ORDER_STATE_PENDING_CANCEL")]
    PendingCancel,
    #[serde(rename = "ORDER_STATE_PENDING_RISK")]
    PendingRisk,
    /// A state this crate does not know yet.
    #[serde(other)]
    Unknown,
}

impl OrderState {
    /// Whether the order can still trade. `Unknown` counts as live: a caller
    /// that releases an order it cannot classify may release one still working.
    pub fn is_live(self) -> bool {
        !matches!(
            self,
            Self::Filled | Self::Canceled | Self::Replaced | Self::Rejected | Self::Expired
        )
    }
}

/// One order, as returned by `GET /v1/order/{id}`.
///
/// Shaped from captured responses (a resting, a canceled and a filled order,
/// 2026-12-15; see `tests/fixtures/order_retrieve_*.json`). The gateway states
/// zero quantities explicitly, so the quantities and the state are required
/// rather than defaulted: a reply missing them is an error, never an order that
/// reads as unfilled.
#[derive(Debug, Clone, Deserialize)]
#[non_exhaustive]
pub struct Order {
    pub id: String,
    #[serde(rename = "marketSlug")]
    pub market_slug: String,
    pub state: OrderState,
    /// Original quantity, in contracts.
    pub quantity: f64,
    /// Cumulative filled quantity.
    #[serde(rename = "cumQuantity")]
    pub cum_quantity: f64,
    /// Remaining unfilled quantity; zero once the order is done.
    #[serde(rename = "leavesQuantity")]
    pub leaves_quantity: f64,
    /// Direction on the market's YES book: a NO buy ([`OrderIntent::BuyShort`])
    /// reports `Sell`. For the order's own direction read `intent` or `action`.
    #[serde(default)]
    pub side: Option<OrderSideDirection>,
    #[serde(default)]
    pub intent: Option<OrderIntent>,
    #[serde(default, rename = "outcomeSide")]
    pub outcome_side: Option<OutcomeSide>,
    #[serde(default)]
    pub action: Option<OrderAction>,
    /// Limit price, on the YES side for NO orders too.
    #[serde(default)]
    pub price: Option<Money>,
    /// Average fill price; `"0.0000"` before any fill.
    #[serde(default, rename = "avgPx")]
    pub avg_px: Option<Money>,
    #[serde(default)]
    pub tif: Option<TimeInForce>,
    #[serde(default, rename = "goodTillTime")]
    pub good_till_time: Option<String>,
    /// Fees charged on this order so far.
    #[serde(default, rename = "commissionNotionalTotalCollected")]
    pub commission_notional_total_collected: Option<Money>,
    #[serde(default, rename = "createTime")]
    pub create_time: Option<String>,
    #[serde(default, rename = "lastTransactTime")]
    pub last_transact_time: Option<String>,
    /// Everything else the gateway sends (`marketMetadata`, `principal`, ...).
    #[serde(flatten)]
    pub extra: std::collections::HashMap<String, serde_json::Value>,
}

/// Wrapper of `GET /v1/order/{id}`.
#[derive(Debug, Clone, Deserialize)]
pub(crate) struct GetOrderResponse {
    pub order: Order,
}

// Events
#[derive(Debug, Clone, Deserialize)]
pub struct EventsResponse {
    #[serde(default)]
    pub events: Vec<UsEvent>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct UsEvent {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub slug: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub category: String,
    #[serde(default)]
    pub start_date: Option<String>,
    #[serde(default)]
    pub end_date: Option<String>,
    #[serde(flatten)]
    pub extra: std::collections::HashMap<String, serde_json::Value>,
}

// Market data helpers
//
// These three types are shaped from captured gateway responses, not from the
// REST reference. Before 0.9.0 they were written to a plausible shape that the
// gateway does not send: root-level `bid`/`ask` and `bids`/`asks`, with levels
// keyed `price`/`quantity`. Every field was `#[serde(default)]`, so `bbo()` and
// `order_book()` returned HTTP 200 and deserialized to entirely empty values
// rather than failing — a silent empty book at every price, indistinguishable
// from a market with no resting orders. The unit tests passed because their
// fixtures were hand-written to the same invented shape.
//
// What `GET /v1/markets/{slug}/bbo` actually returns:
//
// ```json
// {"marketData": {"marketSlug": "...", "bestBid": {"value": "0.2300", "currency": "USD"},
//                 "bestAsk": {"value": "0.7700", "currency": "USD"},
//                 "bidShares": "0", "askShares": "0", "state": "MARKET_STATE_OPEN", ...}}
// ```
//
// and `GET /v1/markets/{slug}/book`:
//
// ```json
// {"marketData": {"bids": [{"px": {"value": "0.2300", "currency": "USD"}, "qty": "8.7600"}],
//                 "offers": [...], "state": "MARKET_STATE_OPEN", ...}}
// ```
//
// Note `offers`, not `asks`, and that a price is a `Money` rather than a bare
// string. Both payloads arrive wrapped in `marketData`, which `MarketDataEnvelope`
// unwraps so callers still receive the inner type.

/// Unwraps the `marketData` object both market-data endpoints wrap their
/// payload in. Internal: callers receive the inner `T`.
#[derive(Debug, Clone, Deserialize)]
pub(crate) struct MarketDataEnvelope<T> {
    #[serde(rename = "marketData")]
    pub(crate) market_data: T,
}

/// One resting level: a price and the shares available at it.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct PriceLevel {
    /// The level's price. `Money`, not a bare string.
    pub px: Money,
    /// Shares resting at this level, as a decimal string.
    #[serde(default)]
    pub qty: String,
}

/// `GET /v1/markets/{slug}/book` — the L2 book for one market.
#[derive(Debug, Clone, Deserialize)]
pub struct OrderBook {
    #[serde(default)]
    pub bids: Vec<PriceLevel>,
    /// The sell side. The gateway calls these `offers`.
    #[serde(default)]
    pub offers: Vec<PriceLevel>,
    /// e.g. `MARKET_STATE_OPEN`, `MARKET_STATE_EXPIRED`. Worth checking before
    /// reading an empty book as thin rather than closed.
    #[serde(default)]
    pub state: String,
}

/// `GET /v1/markets/{slug}/bbo` — top of book for one market.
///
/// `None` means no resting order on that side, which is different from a price
/// of zero. Check `state` before treating an absent side as a thin book.
#[derive(Debug, Clone, Deserialize)]
pub struct BestBidOffer {
    #[serde(rename = "marketSlug", default)]
    pub market_slug: String,
    #[serde(rename = "bestBid", default)]
    pub best_bid: Option<Money>,
    #[serde(rename = "bestAsk", default)]
    pub best_ask: Option<Money>,
    #[serde(rename = "bidShares", default)]
    pub bid_shares: String,
    #[serde(rename = "askShares", default)]
    pub ask_shares: String,
    #[serde(default)]
    pub state: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SettlementPrice {
    #[serde(default)]
    pub symbol: String,
    #[serde(default)]
    pub price: String,
    #[serde(default)]
    pub timestamp: String,
}

// Search
#[derive(Debug, Clone, Deserialize)]
pub struct SearchResults {
    #[serde(default)]
    pub markets: Vec<UsMarket>,
    #[serde(default)]
    pub events: Vec<UsEvent>,
}

// `League` and `Team` placeholders were removed in 0.4.0. They were never
// referenced by any request or response type, and publishing unreachable types
// commits the SDK to a shape the API has not been checked against. They will
// return alongside the endpoints that populate them.

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn outcomes_parse_from_the_gateway_double_encoded_form() {
        // The exact shape that broke `markets().list()` in 0.5.1.
        let market: UsMarket = serde_json::from_str(
            r#"{"slug":"x","outcomes":"[\"Titans\",\"Chargers\"]","outcomePrices":"[\"1\",\"0\"]"}"#,
        )
        .expect("should deserialize");
        assert_eq!(market.outcomes, ["Titans", "Chargers"]);
        assert_eq!(market.outcome_prices, ["1", "0"]);
    }

    #[test]
    fn outcomes_parse_from_a_plain_array() {
        // Accepted so the SDK survives the gateway dropping the encoding.
        let market: UsMarket =
            serde_json::from_str(r#"{"outcomes":["Yes","No"],"outcomePrices":["0.6","0.4"]}"#)
                .expect("should deserialize");
        assert_eq!(market.outcomes, ["Yes", "No"]);
        assert_eq!(market.outcome_prices, ["0.6", "0.4"]);
    }

    #[test]
    fn numeric_elements_are_rendered_rather_than_rejected() {
        let market: UsMarket =
            serde_json::from_str(r#"{"outcomePrices":"[1,0.55]"}"#).expect("should deserialize");
        assert_eq!(market.outcome_prices, ["1", "0.55"]);
    }

    #[test]
    fn absent_null_and_empty_outcomes_all_become_an_empty_vec() {
        for body in [r#"{}"#, r#"{"outcomes":null}"#, r#"{"outcomes":""}"#] {
            let market: UsMarket =
                serde_json::from_str(body).unwrap_or_else(|err| panic!("{body}: {err}"));
            assert!(market.outcomes.is_empty(), "{body}");
        }
    }

    #[test]
    fn a_malformed_encoding_is_an_error_not_a_silent_empty() {
        let err = serde_json::from_str::<UsMarket>(r#"{"outcomes":"[\"unterminated"}"#)
            .expect_err("should fail");
        assert!(
            err.to_string().contains("EOF") || err.to_string().contains("control"),
            "unexpected error: {err}"
        );
    }

    #[test]
    fn market_status_parses_case_insensitively() {
        assert_eq!(MarketStatus::from_api_str("open"), MarketStatus::Open);
        assert_eq!(MarketStatus::from_api_str("OPEN"), MarketStatus::Open);
        assert_eq!(
            MarketStatus::from_api_str("  Closed "),
            MarketStatus::Closed
        );
        assert_eq!(
            MarketStatus::from_api_str("RESOLVED"),
            MarketStatus::Resolved
        );
    }

    #[test]
    fn market_status_falls_back_to_unknown() {
        // A status the SDK does not model must not be an error.
        assert_eq!(MarketStatus::from_api_str("halted"), MarketStatus::Unknown);
        assert_eq!(MarketStatus::from_api_str(""), MarketStatus::Unknown);
    }

    #[test]
    fn parsed_status_reads_the_raw_field() {
        let json = r#"{"id": "m1", "status": "OPEN"}"#;
        let market: UsMarket = serde_json::from_str(json).expect("deserialize");
        // Raw string is preserved, typed view is derived from it.
        assert_eq!(market.status, "OPEN");
        assert_eq!(market.parsed_status(), MarketStatus::Open);
    }

    #[test]
    fn market_sides_deserialize_into_typed_values() {
        let json = r#"{
            "id": "m1",
            "marketSides": [
                {"id": "s1", "identifier": "YES", "price": "0.62", "long": true,
                 "marketSideType": "BINARY", "unmodelledField": 7}
            ]
        }"#;
        let market: UsMarket = serde_json::from_str(json).expect("deserialize");
        assert_eq!(market.market_sides.len(), 1);

        let side = &market.market_sides[0];
        assert_eq!(side.identifier, "YES");
        assert_eq!(side.price, "0.62");
        assert!(side.long);
        // Unmodelled keys survive in `extra` rather than being dropped.
        assert_eq!(
            side.extra.get("unmodelledField"),
            Some(&serde_json::json!(7))
        );
    }

    #[test]
    fn market_sides_tolerate_missing_fields() {
        // Every MarketSide field defaults, so a sparse object must still parse.
        let json = r#"{"id": "m1", "marketSides": [{}]}"#;
        let market: UsMarket = serde_json::from_str(json).expect("deserialize");
        assert_eq!(market.market_sides.len(), 1);
        assert_eq!(market.market_sides[0].identifier, "");
    }

    /// The shape the gateway actually sends (checked live 2026-09-09 across
    /// sports, crypto and politics markets, open and resolved: `0.06` on every
    /// one). It arrived on every market record and was dropped by this crate.
    #[test]
    fn the_fee_coefficient_is_read_from_the_gateway_record() {
        let market: UsMarket = serde_json::from_str(
            r#"{"slug":"cpc-btc-100k-09-30-2026","feeCoefficient":0.06,"orderPriceMinTickSize":0.001}"#,
        )
        .expect("should deserialize");
        assert_eq!(market.fee_coefficient, Some(0.06));
    }

    /// A numeric string is the other spelling this gateway uses for numbers.
    #[test]
    fn the_fee_coefficient_accepts_a_numeric_string() {
        let market: UsMarket =
            serde_json::from_str(r#"{"feeCoefficient":"0.06"}"#).expect("should deserialize");
        assert_eq!(market.fee_coefficient, Some(0.06));
    }

    /// Missing is `None`, never zero: zero would read as a free market, and a
    /// consumer that cannot tell "free" from "not told" would price its entries
    /// as if the fee did not exist — which is the defect this field fixes.
    #[test]
    fn an_absent_or_null_fee_coefficient_is_none_not_zero() {
        for body in [
            r#"{}"#,
            r#"{"feeCoefficient":null}"#,
            r#"{"feeCoefficient":""}"#,
        ] {
            let market: UsMarket =
                serde_json::from_str(body).unwrap_or_else(|err| panic!("{body}: {err}"));
            assert_eq!(market.fee_coefficient, None, "{body}");
        }
        // And an explicit zero is a real value that survives as one.
        let free: UsMarket =
            serde_json::from_str(r#"{"feeCoefficient":0}"#).expect("should deserialize");
        assert_eq!(free.fee_coefficient, Some(0.0));
    }

    /// A coefficient the gateway sent but this crate cannot read is an error,
    /// not a silent `None` — the same rule `json_encoded_array` applies.
    #[test]
    fn an_unreadable_fee_coefficient_is_an_error_not_a_silent_none() {
        for body in [
            r#"{"feeCoefficient":"six percent"}"#,
            r#"{"feeCoefficient":[0.06]}"#,
            r#"{"feeCoefficient":{"value":0.06}}"#,
        ] {
            serde_json::from_str::<UsMarket>(body).expect_err(&format!("{body} should fail"));
        }
    }
}

#[cfg(test)]
mod open_order_tests {
    use super::*;

    /// The documented shape, deserialized field for field.
    #[test]
    fn a_documented_open_order_parses() {
        let json = r#"{"orders":[{
            "id":"ord_123",
            "marketSlug":"cpc-btc-above-yr-12-31-2026-200k",
            "side":"ORDER_SIDE_BUY",
            "type":"ORDER_TYPE_LIMIT",
            "price":{"value":"0.93","currency":"USD"},
            "quantity":8.6,
            "cumQuantity":1.6,
            "leavesQuantity":7.0,
            "tif":"TIME_IN_FORCE_GOOD_TILL_CANCEL",
            "intent":"ORDER_INTENT_BUY_SHORT",
            "outcomeSide":"OUTCOME_SIDE_NO",
            "state":"ORDER_STATE_OPEN",
            "createTime":"2026-08-31T01:00:00Z"
        }]}"#;
        let parsed: GetOpenOrdersResponse =
            serde_json::from_str(json).expect("documented shape parses");
        let o = &parsed.orders[0];
        assert_eq!(o.id, "ord_123");
        assert_eq!(o.market_slug, "cpc-btc-above-yr-12-31-2026-200k");
        assert_eq!(o.side, Some(OrderSideDirection::Buy));
        assert_eq!(o.outcome_side, Some(OutcomeSide::No));
        assert_eq!(o.price.as_ref().unwrap().value, "0.93");
        assert_eq!(o.quantity, 8.6);
        assert_eq!(o.cum_quantity, 1.6);
        assert_eq!(o.tif, Some(TimeInForce::GoodTillCancel));
        assert_eq!(o.intent, Some(OrderIntent::BuyShort));
    }

    /// An unknown enum value must NOT fail the response.
    ///
    /// The caller cancels leftover orders at startup. A parse failure there leaves
    /// real orders working on the venue with nothing managing them, so one
    /// unrecognized value degrading to `Unknown` is much the lesser harm.
    #[test]
    fn an_unknown_enum_value_does_not_fail_the_response() {
        let json = r#"{"orders":[{
            "id":"ord_future",
            "marketSlug":"some-market",
            "side":"ORDER_SIDE_SOMETHING_NEW",
            "outcomeSide":"OUTCOME_SIDE_MAYBE",
            "intent":"ORDER_INTENT_WHATEVER",
            "quantity":1.0
        }]}"#;
        let parsed: GetOpenOrdersResponse =
            serde_json::from_str(json).expect("unknown values tolerated");
        let o = &parsed.orders[0];
        assert_eq!(
            o.id, "ord_future",
            "the id still arrives, which is what cancel needs"
        );
        assert_eq!(o.side, Some(OrderSideDirection::Unknown));
        assert_eq!(o.outcome_side, Some(OutcomeSide::Unknown));
        assert_eq!(o.intent, Some(OrderIntent::Unknown));
    }

    /// A price missing its currency must not fail the response.
    #[test]
    fn a_price_without_a_currency_parses() {
        let parsed: GetOpenOrdersResponse =
            serde_json::from_str(r#"{"orders":[{"id":"ord_px","price":{"value":"0.42"}}]}"#)
                .expect("a partial price must not fail the whole response");
        let price = parsed.orders[0].price.as_ref().unwrap();
        assert_eq!(price.value, "0.42");
        assert_eq!(price.currency, "");
    }

    /// Absent optional fields are absent, not errors.
    #[test]
    fn a_sparse_order_parses() {
        let parsed: GetOpenOrdersResponse =
            serde_json::from_str(r#"{"orders":[{"id":"ord_min"}]}"#).expect("sparse order parses");
        let o = &parsed.orders[0];
        assert_eq!(o.id, "ord_min");
        assert!(o.price.is_none());
        assert!(o.tif.is_none());
        assert_eq!(o.quantity, 0.0);
    }

    /// An empty list is an empty list, and must not be confused with a failure.
    #[test]
    fn an_empty_response_parses() {
        let parsed: GetOpenOrdersResponse =
            serde_json::from_str(r#"{"orders":[]}"#).expect("empty parses");
        assert!(parsed.orders.is_empty());
    }
}

/// Order wire shapes, checked against responses captured from the live API
/// on 2026-12-15 (`tests/fixtures/order_*.json`).
#[cfg(test)]
mod order_wire_tests {
    use super::*;

    const RESTING: &str = include_str!("../tests/fixtures/order_retrieve_resting.json");
    const CANCELED: &str = include_str!("../tests/fixtures/order_retrieve_canceled.json");
    const FILLED: &str = include_str!("../tests/fixtures/order_retrieve_filled.json");

    fn order(json: &str) -> Order {
        serde_json::from_str::<GetOrderResponse>(json)
            .unwrap()
            .order
    }

    #[test]
    fn a_limit_order_serializes_to_the_body_the_gateway_accepted() {
        // The body that placed order EB04ESTG16T5, field for field.
        let req = PlaceOrderRequest::limit(
            "cpc-btc-above-wk-2026-12-18-53000",
            OrderIntent::new(OrderAction::Buy, OrderSide::Long),
            "0.02",
            1.0,
            TimeInForce::GoodTillCancel,
        );
        assert_eq!(
            serde_json::to_value(&req).unwrap(),
            serde_json::json!({
                "marketSlug": "cpc-btc-above-wk-2026-12-18-53000",
                "intent": "ORDER_INTENT_BUY_LONG",
                "type": "ORDER_TYPE_LIMIT",
                "price": {"value": "0.02", "currency": "USD"},
                "quantity": 1.0,
                "tif": "TIME_IN_FORCE_GOOD_TILL_CANCEL",
            })
        );
    }

    #[test]
    fn optional_order_flags_use_the_documented_names() {
        let mut req = PlaceOrderRequest::limit(
            "m",
            OrderIntent::BuyShort,
            "0.40",
            2.0,
            TimeInForce::GoodTillDate,
        );
        req.post_only = true;
        req.good_till_time = Some("2026-12-18T22:00:00Z".into());
        req.synchronous_execution = true;
        let v = serde_json::to_value(&req).unwrap();
        assert_eq!(v["participateDontInitiate"], true);
        assert_eq!(v["goodTillTime"], "2026-12-18T22:00:00Z");
        assert_eq!(v["synchronousExecution"], true);
        for stale in ["symbol", "post_only", "expires_at", "outcomeSide", "action"] {
            assert!(v.get(stale).is_none(), "{stale} must not be sent");
        }
    }

    #[test]
    fn intent_combines_action_and_outcome() {
        use OrderAction::*;
        use OrderSide::*;
        assert_eq!(OrderIntent::new(Buy, Long), OrderIntent::BuyLong);
        assert_eq!(OrderIntent::new(Sell, Long), OrderIntent::SellLong);
        assert_eq!(OrderIntent::new(Buy, Short), OrderIntent::BuyShort);
        assert_eq!(OrderIntent::new(Sell, Short), OrderIntent::SellShort);
    }

    #[test]
    fn the_create_acknowledgement_parses_with_its_id() {
        let ack: PlaceOrderResponse = serde_json::from_str(include_str!(
            "../tests/fixtures/order_create_ack_filled.json"
        ))
        .unwrap();
        assert_eq!(ack.id, "EB04ESTG16T5");
        assert!(ack.executions.is_empty());
        assert_eq!(ack.pending, Some(false));
        // An acknowledgement without an id is an error, not an empty id.
        assert!(serde_json::from_str::<PlaceOrderResponse>(r#"{"executions":[]}"#).is_err());
    }

    #[test]
    fn a_resting_order_reads_as_new_and_unfilled() {
        let o = order(RESTING);
        assert_eq!(o.id, "EB04AX5G16TR");
        assert_eq!(o.market_slug, "cpc-btc-above-wk-2026-12-18-46000");
        assert_eq!(o.state, OrderState::New);
        assert!(o.state.is_live());
        assert_eq!(
            (o.quantity, o.cum_quantity, o.leaves_quantity),
            (1.0, 0.0, 1.0)
        );
        assert_eq!(o.intent, Some(OrderIntent::BuyLong));
        assert_eq!(o.outcome_side, Some(OutcomeSide::Yes));
        assert_eq!(o.side, Some(OrderSideDirection::Buy));
        assert_eq!(o.price.unwrap().value, "0.01");
        assert!(o.extra.contains_key("marketMetadata"));
    }

    #[test]
    fn a_canceled_order_has_nothing_left_and_is_not_live() {
        let o = order(CANCELED);
        assert_eq!(o.state, OrderState::Canceled);
        assert!(!o.state.is_live());
        assert_eq!((o.cum_quantity, o.leaves_quantity), (0.0, 0.0));
    }

    #[test]
    fn a_filled_order_reports_its_fill_and_price() {
        let o = order(FILLED);
        assert_eq!(o.state, OrderState::Filled);
        assert!(!o.state.is_live());
        assert_eq!(
            (o.quantity, o.cum_quantity, o.leaves_quantity),
            (1.0, 1.0, 0.0)
        );
        assert_eq!(o.avg_px.unwrap().value, "0.0200");
        assert_eq!(
            o.commission_notional_total_collected.unwrap().value,
            "0.0000"
        );
    }

    #[test]
    fn a_missing_fill_quantity_is_an_error_not_zero() {
        let mut v: serde_json::Value = serde_json::from_str(FILLED).unwrap();
        v["order"].as_object_mut().unwrap().remove("cumQuantity");
        assert!(serde_json::from_value::<GetOrderResponse>(v).is_err());
    }

    #[test]
    fn an_unknown_state_parses_and_counts_as_live() {
        let mut v: serde_json::Value = serde_json::from_str(RESTING).unwrap();
        v["order"]["state"] = "ORDER_STATE_SOMETHING_NEW".into();
        let o = serde_json::from_value::<GetOrderResponse>(v).unwrap().order;
        assert_eq!(o.state, OrderState::Unknown);
        assert!(o.state.is_live());
    }

    #[test]
    fn cancel_and_batch_bodies_use_the_documented_names() {
        let cancel = CancelOrderParams {
            market_slug: Some("m".into()),
        };
        assert_eq!(
            serde_json::to_value(&cancel).unwrap(),
            serde_json::json!({"marketSlug": "m"})
        );
        assert_eq!(
            serde_json::to_value(CancelAllOrdersParams::default()).unwrap(),
            serde_json::json!({})
        );
        let all: CancelAllOrdersResponse =
            serde_json::from_str(r#"{"canceledOrderIds":["a","b"]}"#).unwrap();
        assert_eq!(all.canceled_order_ids, ["a", "b"]);
        let batch: BatchedOrderResponse =
            serde_json::from_str(r#"{"createdOrderIds":["x","y"]}"#).unwrap();
        assert_eq!(batch.created_order_ids, ["x", "y"]);
        let modify = ModifyOrderRequest {
            price: Some(Money {
                value: "0.3".into(),
                currency: "USD".into(),
            }),
            ..Default::default()
        };
        assert_eq!(
            serde_json::to_value(&modify).unwrap(),
            serde_json::json!({"price": {"value": "0.3", "currency": "USD"}})
        );
    }
}
