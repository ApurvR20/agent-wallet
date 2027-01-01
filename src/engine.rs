use std::collections::HashSet;

use crate::domain::{Order,Rules,Decision, Reason, AskReason};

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

pub fn evaluate(order: &Order, rules: &Rules, spent_today:u64) -> Decision {

    let mut asks: Vec<AskReason> = Vec::new();

    if order.lines.is_empty()  {
        return Decision::Reject(Reason::EmptyOrder);
    }

    if has_zero_values(order) {
        return Decision::Reject(Reason::ZeroValue);
    }

    let total_order = match total(order) {
        Some(value) => value,
        None => return Decision::Reject(Reason::TotalOverflow),
    };

    if total_order + spent_today > rules.daily_budget {
        return Decision::Reject(Reason::OverDailyBudget);
    }

    if total_order > rules.single_order_limit {
        return Decision::Reject(Reason::SingleOrderLimit);
    }

    for line in &order.lines {
        if rules.blocked_sellers.contains(&line.seller) {
            return Decision::Reject(Reason::BlockedSeller);
        } else if rules.blocked_brands.contains(&line.brand) {
            return Decision::Reject(Reason::BlockedBrand);
        } else if rules.blocked_items.contains(&line.item_id) {
            return Decision::Reject(Reason::BlockedItem);
        } else if !rules.approved_sellers.contains(&line.seller) {
            asks.push(AskReason::NewSeller(line.seller.clone()));
        }
    }

    if !asks.is_empty() {
        return Decision::Ask(asks);
    }

    Decision::Approve
}

#[cfg(test)]
mod tests {

use crate::domain::{Line, Reason};

use super::*;

    fn line(quantity: u32, unit_price_paise: u64) -> Line {
        Line {
            item_id: "chg-01".to_string(),
            seller: "acme".to_string(),
            quantity,
            unit_price_paise,
            brand:"generic".to_string()
        }
    }

    fn rules() -> Rules {
        Rules {
            single_order_limit: 100000,
            daily_budget: 200000,
            approved_sellers: HashSet::from(["acme".to_string(), "bingo".to_string()]),
            blocked_sellers: HashSet::from(["badco".to_string()]),
            blocked_items:HashSet::from(["blocked_item".to_string()]),
            blocked_brands:HashSet::from(["blocked_brand".to_string()])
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
    fn zero_quantity(){
        let order = Order{lines:vec![line(0,20)]};
        assert_eq!(evaluate(&order, &rules(), 0),Decision::Reject(Reason::ZeroValue));
    }

    #[test]
    fn zero_price(){
        let order = Order{lines:vec![line(1,0)]};
        assert_eq!(evaluate(&order, &rules(), 0),Decision::Reject(Reason::ZeroValue));
    }

    #[test]
    fn handling_order_type_overflow(){
        let order = Order{lines:vec![line(2,u64::MAX)]};
        assert_eq!(evaluate(&order, &rules(), 0),Decision::Reject(Reason::TotalOverflow));
    }

    #[test]
    fn single_order_over_limit(){
        let order = Order{lines:vec![line(1,100000), line(1,1)]};
        assert_eq!(evaluate(&order, &rules(), 0), Decision::Reject(Reason::SingleOrderLimit));
    }

    #[test]
    fn single_order_on_or_below_limit(){
        let order = Order{lines:vec![line(1,99999), line(1,1)]};
        assert_eq!(evaluate(&order, &rules(), 0), Decision::Approve);

        let order = Order{lines:vec![line(1,9999), line(1,10)]};
        assert_eq!(evaluate(&order, &rules(), 0), Decision::Approve);
    }

    #[test]
    fn not_enough_daily_budget(){
        let order = Order{lines:vec![line(1,30000)]};
        let order2 = Order{lines: vec![line(1,50001)]};
        assert_eq!(evaluate(&order, &rules(), 180000), Decision::Reject(Reason::OverDailyBudget));

        assert_eq!(evaluate(&order2, &rules(), 150000), Decision::Reject(Reason::OverDailyBudget));
    }

    #[test]
    fn boundary_daily_budget(){
        let order2 = Order{lines: vec![line(1,50000)]};
        assert_eq!(evaluate(&order2, &rules(), 150000), Decision::Approve);
    }

    #[test]
    fn empty_order(){
        let order = Order{lines: vec![]};
        assert_eq!(evaluate(&order, &rules(), 0), Decision::Reject(Reason::EmptyOrder));
    }

    #[test]
    fn valid_order_no_rules_tested_yet(){
        let order = Order{lines:vec![line(2,50000)]};
        assert_eq!(evaluate(&order, &rules(), 0),Decision::Approve);
    }

    #[test]
    fn rejects_blocked_seller() {
        let bad = Line {
            seller: "badco".to_string(),
            ..line(1, 100)
        };
        let order = Order { lines: vec![bad] };
        assert_eq!(
            evaluate(&order, &rules(), 0),
            Decision::Reject(Reason::BlockedSeller)
        );
    }

    #[test]
    fn accepts_approved_seller() {
        let good = Line {
            seller: "bingo".to_string(),
            ..line(1, 100)
        };
        let order = Order { lines: vec![good] };
        assert_eq!(
            evaluate(&order, &rules(), 0),
            Decision::Approve
        );
    }

    #[test]
    fn mix_of_sellers() { //currently blocks, will sort later
        let bad = Line {
            seller: "badco".to_string(),
            ..line(1, 100)
        };

        let good = Line {
            seller: "bingo".to_string(),
            ..line(1, 100)
        };

        let order = Order { lines: vec![bad, good] };
        assert_eq!(
            evaluate(&order, &rules(), 0),
            Decision::Reject(Reason::BlockedSeller)
        );
    }

    #[test]
    fn ask_for_new_seller(){

        let good = Line {
            seller: "bingo".to_string(),
            ..line(1, 100)
        };

        let alpha = Line {
            seller: "alpha".to_string(),
            ..line(1, 100)
        };

        let beta = Line {
            seller: "beta".to_string(),
            ..line(1, 100)
        };

        let order = Order { lines: vec![good,alpha,beta] };

        let decision = evaluate(&order, &rules(), 0);

        match decision {
            Decision::Ask(asks) => assert_eq!(asks.len(),2),
            other => panic!("Expected Ask, got {:?}", other)
        }        
    }

    #[test]
    fn reject_blocked_item(){
        let bad_item = Line {
            item_id : "blocked_item".to_string(),
            ..line(1,100)
        };

        let order = Order { lines: vec![bad_item] };
        assert_eq!(evaluate(&order, &rules(), 0), Decision::Reject(Reason::BlockedItem));
    }

    #[test]
    fn reject_blocked_brand(){
        let bad_brand = Line {
            brand : "blocked_brand".to_string(),
            ..line(1,100)
        };

        let order = Order { lines: vec![bad_brand] };
        assert_eq!(evaluate(&order, &rules(), 0), Decision::Reject(Reason::BlockedBrand));
    }   
}