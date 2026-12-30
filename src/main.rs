enum Decision {
    Approve,
    Reject,
    Ask,
}

struct Line {
    item_id: String,
    seller: String,
    quantity: u32,
    unit_price_paise: u64,
}

struct Order {
    lines: Vec<Line>,
}

struct Rules {
    single_order_limit:u64,
    daily_budget:u64,
    approval_threshold_paise: u64,
    approved_sellers: Vec<String>
}

fn total(order: &Order) -> Option<u64> {
    let mut total_order: u64 = 0;
    for line in &order.lines {
        let cost = u64::from(line.quantity).checked_mul(line.unit_price_paise)?;
        total_order = total_order.checked_add(cost)?;
    }
    Some(total_order)
}

// fn evaluate(order: &Order, rules: &Rules) -> Decision {
    

// }

fn main() {

}