//All monetary values are in paise

use crate::Decision::{Approve, Reject};

#[derive(Debug, PartialEq)]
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

fn has_zero_values(order: &Order) -> bool {

    for line in &order.lines {
        if line.quantity == 0 || line.unit_price_paise == 0 {
            return true;
        }
    }

    false
}

fn total(order: &Order) -> Option<u64> {
    let mut total_order: u64 = 0;
    for line in &order.lines {
        let cost = u64::from(line.quantity).checked_mul(line.unit_price_paise)?;
        total_order = total_order.checked_add(cost)?;
    }
    Some(total_order)
}

fn evaluate(order: &Order, rules: &Rules) -> Decision {

    if order.lines.is_empty() {
        return Reject;
    }

    if has_zero_values(order) {
        return Reject;
    }

    let total_order = match total(order) {
        Some(value) => value,
        None => return Decision::Reject,
    };

    Approve
}

fn main() {

}

#[cfg(test)]
mod tests {
    use std::{assert_eq, vec};

    use super::*;

    fn rules() -> Rules {
        Rules {
            single_order_limit: 100000,
            daily_budget: 200000,
            approval_threshold_paise: 80_000,
            approved_sellers: vec!["acme".to_string()],
        }
    }

    fn line(quantity: u32, unit_price_paise: u64) -> Line {
        Line {
            item_id: "chg-01".to_string(),
            seller: "acme".to_string(),
            quantity,
            unit_price_paise,
        }
    }

    #[test]
    fn totals_one_line() {
        let order = Order { lines: vec![line(2, 30000)] };
        assert_eq!(total(&order), Some(60000));
    }

    #[test]
    fn totals_two_line() {
        let order = Order { lines:vec![line(1,60000), line(1,50000)]};
        assert_eq!(total(&order),Some(110000));
    }

    #[test]
    fn price_overflow() {
        let order = Order { lines: vec![line(2,u64::MAX)]};
        assert_eq!(total(&order), None);
    }

    #[test]
    fn empty_order(){
        let order = Order{lines: vec![]};
        assert_eq!(evaluate(&order, &rules()), Decision::Reject);
    }

    #[test]
    fn zero_quantity(){
        let order = Order{lines:vec![line(0,20)]};
        assert_eq!(evaluate(&order, &rules()),Reject);
    }

    #[test]
    fn zero_price(){
        let order = Order{lines:vec![line(1,0)]};
        assert_eq!(evaluate(&order, &rules()),Reject);
    }

    #[test]
    fn handling_order_with_overflow(){
        let order = Order{lines:vec![line(2,u64::MAX)]};
        assert_eq!(evaluate(&order, &rules()),Reject);
    }

    #[test]
    fn valid_order_no_rules_tested_yet(){
        let order = Order{lines:vec![line(2,50000)]};
        assert_eq!(evaluate(&order, &rules()),Approve);
    }
}