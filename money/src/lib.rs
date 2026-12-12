use std::fmt;

pub trait AnyMoney: fmt::Display {
    fn amount(&self) -> i32;

    fn times(&self, multiplier: i32) -> impl AnyMoney {
        Money::new(self.amount() * multiplier, self.currency())
    }

    fn equals<T: AnyMoney>(&self, other: &T) -> bool {
        self.amount() == other.amount() && self.currency() == other.currency()
    }

    fn currency(&self) -> &'static str;
}

pub struct Money {
    amount: i32,
    currency: &'static str,
}

impl Money {
    pub fn new(amount: i32, currency: &'static str) -> Self {
        Self { amount, currency }
    }
}

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}", self.amount, self.currency)
    }
}

impl AnyMoney for Money {
    fn amount(&self) -> i32 {
        self.amount
    }

    fn currency(&self) -> &'static str {
        self.currency
    }
}

pub struct Dollar {
    amount: i32,
    currency: &'static str,
}

impl Dollar {
    pub fn new(amount: i32, currency: &'static str) -> Self {
        Self { amount, currency }
    }
}

impl fmt::Display for Dollar {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}", self.amount, self.currency)
    }
}

impl AnyMoney for Dollar {
    fn amount(&self) -> i32 {
        self.amount
    }

    fn currency(&self) -> &'static str {
        self.currency
    }
}

pub struct Franc {
    amount: i32,
    currency: &'static str,
}

impl Franc {
    pub fn new(amount: i32, currency: &'static str) -> Self {
        Self { amount, currency }
    }
}

impl fmt::Display for Franc {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}", self.amount, self.currency)
    }
}

impl AnyMoney for Franc {
    fn amount(&self) -> i32 {
        self.amount
    }

    fn currency(&self) -> &'static str {
        self.currency
    }
}

pub fn dollar(amount: i32) -> impl AnyMoney {
    Dollar::new(amount, "USD")
}

pub fn franc(amount: i32) -> impl AnyMoney {
    Franc::new(amount, "CHF")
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
    fn test_franc_multiplication() {
        let five = franc(5);
        assert!(
            franc(10).equals(&five.times(2)),
            "expected: <{}>, but was: <{}>",
            franc(10),
            five.times(2)
        );
        assert!(franc(15).equals(&five.times(3)));
    }

    #[test]
    fn test_equality() {
        assert!(dollar(5).equals(&dollar(5)));
        assert!(!dollar(5).equals(&dollar(6)));
        assert!(franc(5).equals(&franc(5)));
        assert!(!franc(5).equals(&franc(6)));
        assert!(!franc(5).equals(&dollar(5)));
    }

    #[test]
    fn test_currency() {
        assert_eq!("USD", dollar(1).currency());
        assert_eq!("CHF", franc(1).currency());
    }

    #[test]
    fn test_different_class_equality() {
        assert!(Money::new(10, "CHF").equals(&Franc::new(10, "CHF")));
    }
}
