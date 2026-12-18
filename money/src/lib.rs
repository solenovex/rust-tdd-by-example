use std::collections::HashMap;
use std::fmt;

pub trait Expression {
    fn reduce(&self, bank: &Bank, to: &'static str) -> Money;

    fn plus<E: Expression>(self, addend: E) -> Sum<Self, E>
    where
        Self: Sized;

    fn times(&self, multiplier: i32) -> Self
    where
        Self: Sized;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Money {
    amount: i32,
    currency: &'static str,
}

impl Money {
    pub fn new(amount: i32, currency: &'static str) -> Self {
        Self { amount, currency }
    }

    pub fn equals(&self, other: &Self) -> bool {
        self.amount == other.amount && self.currency == other.currency
    }

    pub fn currency(&self) -> &'static str {
        self.currency
    }
}

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}", self.amount, self.currency)
    }
}

impl Expression for Money {
    fn reduce(&self, bank: &Bank, to: &'static str) -> Money {
        let rate = bank.rate(self.currency, to);
        Money::new(self.amount / rate, to)
    }

    fn plus<E: Expression>(self, addend: E) -> Sum<Self, E> {
        Sum::new(self, addend)
    }

    fn times(&self, multiplier: i32) -> Self {
        Self::new(self.amount * multiplier, self.currency)
    }
}

pub struct Sum<A: Expression, B: Expression> {
    pub augend: A,
    pub addend: B,
}

impl<A: Expression, B: Expression> Sum<A, B> {
    pub fn new(augend: A, addend: B) -> Self {
        Self { augend, addend }
    }
}

impl<A: Expression, B: Expression> Expression for Sum<A, B> {
    fn reduce(&self, bank: &Bank, to: &'static str) -> Money {
        let augend = self.augend.reduce(bank, to);
        let addend = self.addend.reduce(bank, to);
        Money::new(augend.amount + addend.amount, to)
    }

    fn plus<E: Expression>(self, addend: E) -> Sum<Self, E>
    where
        Self: Sized,
    {
        Sum::new(self, addend)
    }

    fn times(&self, multiplier: i32) -> Sum<A, B> {
        Sum::new(self.augend.times(multiplier), self.addend.times(multiplier))
    }
}

#[derive(Default)]
pub struct Bank {
    rates: HashMap<Pair, i32>,
}

impl Bank {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn reduce(&self, source: &dyn Expression, to: &'static str) -> Money {
        source.reduce(self, to)
    }

    pub fn add_rate(&mut self, from: &'static str, to: &'static str, rate: i32) {
        self.rates.insert(Pair::new(from, to), rate);
    }

    pub fn rate(&self, from: &'static str, to: &'static str) -> i32 {
        if from == to {
            return 1;
        }
        self.rates[&Pair::new(from, to)]
    }
}

#[derive(PartialEq, Eq, Hash)]
struct Pair {
    from: &'static str,
    to: &'static str,
}

impl Pair {
    fn new(from: &'static str, to: &'static str) -> Self {
        Self { from, to }
    }
}

pub fn dollar(amount: i32) -> Money {
    Money::new(amount, "USD")
}

pub fn franc(amount: i32) -> Money {
    Money::new(amount, "CHF")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_multiplication() {
        let five = dollar(5);
        assert!(dollar(10).equals(&five.times(2)));
        assert!(dollar(15).equals(&five.times(3)));
    }

    #[test]
    fn test_equality() {
        assert!(dollar(5).equals(&dollar(5)));
        assert!(!dollar(5).equals(&dollar(6)));
        assert!(!franc(5).equals(&dollar(5)));
    }

    #[test]
    fn test_currency() {
        assert_eq!("USD", dollar(1).currency());
        assert_eq!("CHF", franc(1).currency());
    }

    #[test]
    fn test_simple_addition() {
        let five = dollar(5);
        let sum = five.plus(five);
        let bank = Bank::new();
        let reduced = bank.reduce(&sum, "USD");
        assert_eq!(dollar(10), reduced);
    }

    #[test]
    fn test_plus_returns_sum() {
        let five = dollar(5);
        let sum = five.plus(five);
        assert_eq!(five, sum.augend);
        assert_eq!(five, sum.addend);
    }

    #[test]
    fn test_reduce_sum() {
        let sum = Sum::new(dollar(3), dollar(4));
        let bank = Bank::new();
        let result = bank.reduce(&sum, "USD");
        assert_eq!(dollar(7), result);
    }

    #[test]
    fn test_reduce_money() {
        let bank = Bank::new();
        let result = bank.reduce(&dollar(1), "USD");
        assert_eq!(dollar(1), result)
    }

    #[test]
    fn test_reduce_money_different_currency() {
        let mut bank = Bank::new();
        bank.add_rate("CHF", "USD", 2);
        let result = bank.reduce(&franc(2), "USD");
        assert_eq!(dollar(1), result);
    }

    #[test]
    fn test_identity_rate() {
        assert_eq!(1, Bank::new().rate("USD", "USD"));
    }

    #[test]
    fn test_mixed_addition() {
        let five_bucks = dollar(5);
        let ten_francs = franc(10);
        let mut bank = Bank::new();
        bank.add_rate("CHF", "USD", 2);
        let result = bank.reduce(&five_bucks.plus(ten_francs), "USD");
        assert_eq!(dollar(10), result)
    }

    #[test]
    fn test_sum_plus_money() {
        let five_bucks = dollar(5);
        let ten_francs = franc(10);
        let mut bank = Bank::new();
        bank.add_rate("CHF", "USD", 2);
        let sum = Sum::new(five_bucks, ten_francs).plus(five_bucks);
        let result = bank.reduce(&sum, "USD");
        assert_eq!(dollar(15), result)
    }

    #[test]
    fn test_sum_times() {
        let five_bucks = dollar(5);
        let ten_francs = franc(10);
        let mut bank = Bank::new();
        bank.add_rate("CHF", "USD", 2);
        let sum = Sum::new(five_bucks, ten_francs).times(2);
        let result = bank.reduce(&sum, "USD");
        assert_eq!(dollar(20), result)
    }
}
