use std::fmt;

pub struct Money {
    amount: i32,
    currency: &'static str,
}

impl Money {
    pub fn new(amount: i32, currency: &'static str) -> Self {
        Self { amount, currency }
    }

    pub fn times(&self, multiplier: i32) -> Self {
        Self::new(self.amount * multiplier, self.currency)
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
}
