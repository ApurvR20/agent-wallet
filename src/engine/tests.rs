use crate::domain::{Line, Reason};
use std::collections::HashSet;

use super::*;

fn line(quantity: u32, unit_price: u64) -> Line {
    Line {
        item_id: "chg-01".to_string(),
        seller: "acme".to_string(),
        quantity,
        unit_price,
        brand:"generic".to_string()
    }
}

fn rules() -> Rules {
    Rules {
        single_order_limit: 100000,
        daily_budget: 200000,
        approved_sellers: HashSet::from(["acme".to_string(), "bingo".to_string()]),
        blocked : Blocklist { 
            sellers: HashSet::from(["badco".to_string()]), 
            items: HashSet::from(["blocked_item".to_string()]), 
            brands: HashSet::from(["blocked_brand".to_string()])
        }
    }
}

fn decide(order: &Order, spent_today: u64) -> Decision {
    evaluate(order, &rules(), spent_today, &HashMap::from([("chg-01".to_string(), ItemRecord { last_unit_price: u64::MAX })]))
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
    assert_eq!(decide(&order,  0),Decision::Reject(Reason::ZeroValue));
}

#[test]
fn zero_price(){
    let order = Order{lines:vec![line(1,0)]};
    assert_eq!(decide(&order,  0),Decision::Reject(Reason::ZeroValue));
}

#[test]
fn handling_order_type_overflow(){
    let order = Order{lines:vec![line(2,u64::MAX)]};
    assert_eq!(decide(&order,  0),Decision::Reject(Reason::TotalOverflow));
}

#[test]
fn single_order_over_limit(){
    let order = Order{lines:vec![line(1,100000), line(1,1)]};
    assert_eq!(decide(&order,  0), Decision::Reject(Reason::SingleOrderLimit));
}

#[test]
fn single_order_on_or_below_limit(){
    let order = Order{lines:vec![line(1,99999), line(1,1)]};
    assert_eq!(decide(&order,  0), Decision::Approve);

    let order = Order{lines:vec![line(1,9999), line(1,10)]};
    assert_eq!(decide(&order,  0), Decision::Approve);
}

#[test]
fn not_enough_daily_budget(){
    let order = Order{lines:vec![line(1,30000)]};
    let order2 = Order{lines: vec![line(1,50001)]};
    assert_eq!(decide(&order,  180000), Decision::Reject(Reason::OverDailyBudget));

    assert_eq!(decide(&order2, 150000), Decision::Reject(Reason::OverDailyBudget));
}

#[test]
fn boundary_daily_budget(){
    let order2 = Order{lines: vec![line(1,50000)]};
    assert_eq!(decide(&order2, 150000), Decision::Approve);
}

#[test]
fn empty_order(){
    let order = Order{lines: vec![]};
    assert_eq!(decide(&order,  0), Decision::Reject(Reason::EmptyOrder));
}

#[test]
fn valid_order_no_rules_tested_yet(){
    let order = Order{lines:vec![line(2,50000)]};
    assert_eq!(decide(&order,  0),Decision::Approve);
}

#[test]
fn rejects_blocked_seller() {
    let bad = Line {
        seller: "badco".to_string(),
        ..line(1, 100)
    };
    let order = Order { lines: vec![bad] };
    assert_eq!(
        decide(&order,  0),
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
        decide(&order,  0),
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
        decide(&order,  0),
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

    let decision = decide(&order,  0);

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
    assert_eq!(decide(&order,  0), Decision::Reject(Reason::BlockedItem));
}

#[test]
fn reject_blocked_brand(){
    let bad_brand = Line {
        brand : "blocked_brand".to_string(),
        ..line(1,100)
    };

    let order = Order { lines: vec![bad_brand] };
    assert_eq!(decide(&order,  0), Decision::Reject(Reason::BlockedBrand));
}   

fn history() -> HashMap<String, ItemRecord> {
HashMap::from([(
    "chg-01".to_string(),
    ItemRecord { last_unit_price: 100 },
)])
}

fn decide_with_history(quantity: u32, price: u64) -> Decision {
let order = Order { lines: vec![line(quantity, price)] };
evaluate(&order, &rules(), 0, &history())
}

#[test]
fn lower_or_equal_price_approves() {
assert_eq!(decide_with_history(2, 99), Decision::Approve);
assert_eq!(decide_with_history(2, 100), Decision::Approve);
}

#[test]
fn higher_price_asks() {
assert_eq!(
    decide_with_history(2, 101),
    Decision::Ask(vec![AskReason::IncreasedPrice("chg-01".to_string(), 101, 100)])
);
}

#[test]
fn ask_for_new_seller_and_price_increase(){

    let new_seller = Line {
    seller: "new_seller".to_string(),
    ..line(1, 200)
    };

    let order = Order { lines: vec![new_seller] };

    assert_eq!(evaluate(&order, &rules(), 0, &history()), Decision::Ask(vec![AskReason::NewSeller("new_seller".to_string()), AskReason::IncreasedPrice("chg-01".to_string(), 200, 100)]));
}

#[test]
fn new_item_order(){
    let new_item = Line {
        item_id : "tv-01".to_string(),
        ..line(1, 15000)
    };

    let order = Order{lines: vec![new_item]};
    assert_eq!(evaluate(&order, &rules(), 0, &history()), Decision::Ask(vec![AskReason::FirstTimeBuy("tv-01".to_string(), 15000)]));
}