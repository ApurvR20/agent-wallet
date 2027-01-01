use std::collections::HashSet;

#[derive(Debug, PartialEq)]
pub enum Decision {
    Approve,
    Reject(Reason),
    Ask(Vec<AskReason>),
}

#[derive(Debug, PartialEq)]
pub enum AskReason {
    NewSeller(String)
}

#[derive(Debug, PartialEq)]
pub enum Reason {
    EmptyOrder,
    ZeroValue,
    TotalOverflow,
    BlockedSeller,
    BlockedItem,
    BlockedBrand,
    OverOrderLimit,
    OverDailyBudget,
}

pub struct Line {
    pub item_id: String,
    pub brand: String,
    pub seller: String,
    pub quantity: u32,
    pub unit_price_paise: u64,

}

pub struct Order {
    pub lines: Vec<Line>,
}

pub struct Rules {
    pub single_order_limit:u64,
    pub daily_budget:u64,
    pub approval_threshold_paise: u64,
    pub approved_sellers: HashSet<String>, 
    pub blocked_sellers: HashSet<String>,
    pub blocked_items: HashSet<String>,
    pub blocked_brands: HashSet<String>
}