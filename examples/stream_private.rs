//! Stream private account events — orders, positions, and balances.
//!
//! ```sh
//! cargo run --example stream_private
//! ```
//!
//! This is a separate socket from market data (`/v1/ws/private` rather than
//! `/v1/ws/markets`), so it needs its own connection and always needs
//! credentials: `POLYMARKET_US_KEY_ID` / `POLYMARKET_US_SECRET_KEY`.

use polymarket_us::{
    PolymarketUsError, PrivateStreamClient, PrivateSubscription, StreamControlEvent,
    StreamDataEvent, StreamMessageKind, UsAuth,
};

#[tokio::main]
async fn main() -> Result<(), PolymarketUsError> {
    let client = PrivateStreamClient::new(UsAuth::from_env()?);

    let mut stream = client
        .connect(vec![
            PrivateSubscription::orders(),
            PrivateSubscription::positions(),
            PrivateSubscription::account_balances(),
        ])
        .await?;

    println!("streaming account events — press Ctrl-C to stop");

    while let Some(message) = stream.next().await {
        match message.kind {
            StreamMessageKind::Data(event @ StreamDataEvent::OrderUpdate(_)) => {
                match event.order_execution() {
                    Some(Ok(execution)) if execution.execution_type.is_fill() => println!(
                        "fill: {} {} @ {} (YES price), order {:?} {}/{}",
                        execution.order.market_slug,
                        execution.last_shares.unwrap_or(0.0),
                        execution
                            .last_px
                            .as_ref()
                            .map(|m| m.value.as_str())
                            .unwrap_or("-"),
                        execution.order.state,
                        execution.order.cum_quantity,
                        execution.order.quantity,
                    ),
                    Some(Ok(execution)) => println!(
                        "order {}: {:?} -> {:?}",
                        execution.order.id, execution.execution_type, execution.order.state
                    ),
                    Some(Err(err)) => eprintln!("unreadable order update: {err}"),
                    None => {}
                }
            }
            StreamMessageKind::Data(StreamDataEvent::OrderSnapshot(payload)) => {
                println!("open orders: {payload}");
            }
            StreamMessageKind::Data(event @ StreamDataEvent::PositionUpdate(_)) => {
                match event.position_change() {
                    Some(Ok(change)) => println!(
                        "position: {:?} -> {:?}",
                        change.before_position.map(|p| p.net_position),
                        change.after_position.map(|p| p.net_position),
                    ),
                    Some(Err(err)) => eprintln!("unreadable position update: {err}"),
                    None => {}
                }
            }
            StreamMessageKind::Data(StreamDataEvent::PositionSnapshot(payload)) => {
                println!("positions: {payload}");
            }
            StreamMessageKind::Data(StreamDataEvent::BalanceSnapshot(payload))
            | StreamMessageKind::Data(StreamDataEvent::BalanceUpdate(payload)) => {
                println!("balance: {payload}");
            }
            StreamMessageKind::Control(StreamControlEvent::Error(err)) => {
                eprintln!("stream error: {err}");
            }
            StreamMessageKind::Control(StreamControlEvent::Closed) => break,
            other => println!("{other:?}"),
        }
    }

    Ok(())
}
