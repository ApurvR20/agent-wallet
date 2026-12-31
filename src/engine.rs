use crate::domain::{Decision, Line, Order, Rules, Reason};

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

pub fn evaluate(order: &Order, rules: &Rules) -> Decision {

    if order.lines.is_empty() {
        return Decision::Reject(Reason::EmptyOrder);
    }

    if has_zero_values(order) {
        return Decision::Reject(Reason::ZeroValue);
    }

    let total_order = match total(order) {
        Some(value) => value,
        None => return Decision::Reject(Reason::TotalOverflow),
    };

    Decision::Approve
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(quantity: u32, unit_price_paise: u64) -> Line {
        Line {
            item_id: "chg-01".to_string(),
            seller: "acme".to_string(),
            quantity,
            unit_price_paise,
        }
    }

    fn rules() -> Rules {
        Rules {
            single_order_limit: 100000,
            daily_budget: 200000,
            approval_threshold_paise: 80_000,
            approved_sellers: vec!["acme".to_string()],
            blocked_sellers: vec![]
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
        assert_eq!(evaluate(&order, &rules()),Decision::Reject(Reason::ZeroValue));
    }

    #[test]
    fn zero_price(){
        let order = Order{lines:vec![line(1,0)]};
        assert_eq!(evaluate(&order, &rules()),Decision::Reject(Reason::ZeroValue));
    }

    #[test]
    fn handling_order_type_overflow(){
        let order = Order{lines:vec![line(2,u64::MAX)]};
        assert_eq!(evaluate(&order, &rules()),Decision::Reject(Reason::TotalOverflow));
    }

    #[test]
    fn empty_order(){
        let order = Order{lines: vec![]};
        assert_eq!(evaluate(&order, &rules()), Decision::Reject(Reason::EmptyOrder));
    }

    #[test]
    fn valid_order_no_rules_tested_yet(){
        let order = Order{lines:vec![line(2,50000)]};
        assert_eq!(evaluate(&order, &rules()),Decision::Approve);
    }
}