use std::any::TypeId;

pub trait Money: 'static {
    fn amount(&self) -> i32;

    fn times(&self, multiplier: i32) -> impl Money;

    fn equals<T: Money>(&self, other: &T) -> bool {
        self.amount() == other.amount() && TypeId::of::<Self>() == TypeId::of::<T>()
    }

    fn currency(&self) -> &str;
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

impl Money for Dollar {
    fn amount(&self) -> i32 {
        self.amount
    }

    fn times(&self, multiplier: i32) -> impl Money {
        dollar(self.amount * multiplier)
    }

    fn currency(&self) -> &str {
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

impl Money for Franc {
    fn amount(&self) -> i32 {
        self.amount
    }

    fn times(&self, multiplier: i32) -> impl Money {
        franc(self.amount * multiplier)
    }

    fn currency(&self) -> &str {
        self.currency
    }
}

pub fn dollar(amount: i32) -> impl Money {
    Dollar::new(amount, "USD")
}

pub fn franc(amount: i32) -> impl Money {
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
        assert!(franc(10).equals(&five.times(2)));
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
}
