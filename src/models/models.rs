use std::collections::{
    HashMap,
    VecDeque,
    BTreeMap,
};

/// Maintaining the type aliases for readability
pub type Price = u64;
pub type Quantity = u64;
pub type OrderId = u64;
pub type Timestamp = u64;
pub type TraderId = u64;
pub type OrderQueue = VecDeque<Order>;
pub type PriceLevel = BTreeMap<Price, OrderQueue>;
pub type OrderIndex = HashMap<OrderId, OrderLocator>;

/// Bid -> Willing to pay this much
/// Ask -> Willing to sell for this much
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Side {
    Bid,
    Ask,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum OrderStatus {
    Active,
    PartiallyFilled,
    Filled,
    Cancelled,
}

pub struct Order {
    pub order_id: OrderId,
    pub trader_id: TraderId,
    pub side: Side,
    pub price: Price,
    pub quantity: Quantity,
    pub remaining: Quantity,
    pub timestamp: Timestamp,
    pub status: OrderStatus,
}

pub struct TradeEvent {
    pub buyer: TraderId,
    pub seller: TraderId,
    pub quantity: Quantity,
    pub price: Price,
    pub maker_order_id: OrderId,
    pub taker_order_id: OrderId,
    pub timestamp: Timestamp,
}

pub struct OrderLocator {
    pub side: Side,
    pub price: Price,
    pub queue_index: usize,
}

pub struct OrderBook {
    pub bid: PriceLevel,
    pub ask: PriceLevel,
    pub order_idx: OrderIndex,
}

impl OrderBook {
    pub fn new() -> OrderBook {
        Self {
            bid: BTreeMap::new(),
            ask: BTreeMap::new(),
            order_idx: HashMap::new(),
        }
    }

    pub fn place_order(&mut self, order: Order) {
        let side = order.side;
        let price = order.price;
        let order_id = order.order_id;

        let book_side = match side {
            Side::Bid => &mut self.bid,
            Side::Ask => &mut self.ask,
        };

        let queue = book_side.entry(order.price).or_insert_with(VecDeque::new);
        let queue_index = queue.len();
        queue.push_back(order);

        self.order_idx.insert(
            order_id,
            OrderLocator {
                side,
                price,
                queue_index,
            },
        );
    }
}
