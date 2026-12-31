#[derive(Debug, PartialEq)]
pub enum Decision {
    Approve,
    Reject(Reason),
    Ask,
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
    pub approved_sellers: Vec<String>, 
    pub blocked_sellers: Vec<String>
}