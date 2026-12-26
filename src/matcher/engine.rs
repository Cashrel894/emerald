use crate::matcher::order::{Amendment, NewOrder, OrderId, Price};

pub struct Engine {}

impl Engine {
    pub fn new() -> Self {
        todo!()
    }

    pub fn place(&mut self, order_id: OrderId, order: NewOrder) {
        todo!()
    }

    pub fn cancel(&mut self, order_id: OrderId) {
        todo!()
    }

    pub fn modify(&mut self, order_id: OrderId, amendment: Amendment) {
        todo!()
    }

    pub fn best_ask(&self) -> Option<Price> {
        todo!()
    }

    pub fn best_bid(&self) -> Option<Price> {
        todo!()
    }
}
