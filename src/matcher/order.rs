pub struct OrderId(pub u64);

pub enum Side {
    Ask,
    Bid,
}

pub struct Price {
    ticks: i64,
}

impl Price {
    pub fn new(ticks: i64) -> Self {
        Self { ticks }
    }

    pub fn ticks(&self) -> i64 {
        self.ticks
    }
}

pub struct Qty(pub u32);

pub struct NewOrder {
    pub side: Side,
    pub price: Price,
    pub qty: Qty,
    pub ioc: bool,
}

pub struct Amendment {
    pub new_price: Price,
    pub new_qty: Qty,
}
