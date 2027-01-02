//need differentiation bw unit price and actual price for goods that cant be unit priced?
//does evaluate needs to have access to past price ledger, or helper function is better?

use std::collections::{HashMap};

use crate::domain::{AskReason, Blocklist, Decision, ItemRecord, Line, Order, Reason, Rules};

fn has_zero_values(order: &Order) -> bool {

    for line in &order.lines {
        if line.quantity == 0 || line.unit_price == 0 {
            return true;
        }
    }
    false
}

fn total(order: &Order) -> Option<u64> {
    let mut total_order: u64 = 0;
    for line in &order.lines {
        let cost = u64::from(line.quantity).checked_mul(line.unit_price)?;
        total_order = total_order.checked_add(cost)?;
    }
    Some(total_order)
}

fn price_increased(line: &Line, history: &HashMap<String, ItemRecord>) -> bool {

    history
    .get(&line.item_id)
    .is_some_and(|record| line.unit_price > record.last_unit_price)
}

fn blocked_reason(line: &Line, blocked : &Blocklist) -> Option<Reason>{
    
    if blocked.sellers.contains(&line.seller) {
        Some(Reason::BlockedSeller)
    } else if blocked.brands.contains(&line.brand) {
        Some(Reason::BlockedBrand)
    } else if blocked.items.contains(&line.item_id) {
        Some(Reason::BlockedItem)
    } else {
        None
    }
}

fn collect_asks(
    line: &Line,
    rules: &Rules,
    history: &HashMap<String, ItemRecord>,
) -> Vec<AskReason> {

    let mut asks: Vec<AskReason> = Vec::new();

    if !rules.approved_sellers.contains(&line.seller) {
        asks.push(AskReason::NewSeller(line.seller.clone()));
    }

    if price_increased(line, history) {
        if let Some(record) = history.get(&line.item_id) {
            asks.push(AskReason::IncreasedPrice(
            line.item_id.clone(),
            line.unit_price,
            record.last_unit_price
            ));
        }
    }

    asks
}

pub fn evaluate(order: &Order, rules: &Rules, spent_today:u64, history:&HashMap<String,ItemRecord>) -> Decision {

    let mut asks: Vec<AskReason> = Vec::new();

    if order.lines.is_empty()  {
        return Decision::Reject(Reason::EmptyOrder);
    }
    if has_zero_values(order) {
        return Decision::Reject(Reason::ZeroValue);
    }
    for line in &order.lines {

        if let Some(reason) = blocked_reason(line, &rules.blocked) {
            return Decision::Reject(reason);
        }
        asks.extend(collect_asks(line, rules, history));   
    }
    
    let total_order = match total(order) {
        Some(value) => value,
        None => return Decision::Reject(Reason::TotalOverflow),
    };

    if total_order > rules.single_order_limit {
        return Decision::Reject(Reason::SingleOrderLimit);
    }

    if total_order + spent_today > rules.daily_budget {
        return Decision::Reject(Reason::OverDailyBudget);
    }

    if !asks.is_empty() {
        return Decision::Ask(asks);
    }

    Decision::Approve
}

#[cfg(test)]
mod tests;