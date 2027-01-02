use std::collections::HashSet;

#[derive(Debug, PartialEq)]
pub enum Decision {
    Approve,
    Reject(Reason),
    Ask(Vec<AskReason>),
}

#[derive(Debug, PartialEq)]
pub enum AskReason {
    NewSeller(String),
    IncreasedPrice(String,u64,u64), //item_id,new price, old price,
    FirstTimeBuy(String, u64)
}

#[derive(Debug, PartialEq)]
pub enum Reason {
    EmptyOrder,
    ZeroValue,
    TotalOverflow,
    BlockedSeller,
    BlockedItem,
    BlockedBrand,
    SingleOrderLimit,
    OverDailyBudget,
}

pub struct Line {
    pub item_id: String,
    pub brand: String,
    pub seller: String,
    pub quantity: u32,
    pub unit_price: u64,
}

pub struct Order {
    pub lines: Vec<Line>,
}

pub struct Blocklist {
    pub sellers: HashSet<String>,
    pub items: HashSet<String>,
    pub brands: HashSet<String>
}

pub struct Rules {
    pub single_order_limit:u64,
    pub daily_budget:u64,
    pub approved_sellers: HashSet<String>, 
    pub blocked: Blocklist
}

pub struct ItemRecord {
    pub last_unit_price:u64,
}