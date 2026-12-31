//All monetary values are in paise

mod domain;
mod engine;
use crate::domain::{Decision, Reason, Rules, Line, Order};
use crate::engine::evaluate;


fn main() {

}

#[cfg(test)]
mod tests {
    use std::{assert_eq, vec};
    use super::*;
}