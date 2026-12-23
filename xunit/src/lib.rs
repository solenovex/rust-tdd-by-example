pub trait Fixture {
    fn set_up(&mut self) {}
    fn tear_down(&mut self) {}
}

pub struct TestCase<T> {
    pub fixture: T,
    method: fn(&mut T),
}

impl<T: Fixture> TestCase<T> {
    pub fn new(fixture: T, method: fn(&mut T)) -> Self {
        Self { fixture, method }
    }

    pub fn run(&mut self) {
        self.fixture.set_up();
        (self.method)(&mut self.fixture);
        self.fixture.tear_down();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct WasRun {
        log: String,
    }

    impl WasRun {
        fn new() -> Self {
            Self {
                log: String::new(),
            }
        }

        fn test_method(&mut self) {
            self.log.push_str("test_method ");
        }
    }

    impl Fixture for WasRun {
        fn set_up(&mut self) {
            self.log = "set_up ".to_string();
        }
        fn tear_down(&mut self) {
            self.log.push_str("tear_down ");
        }
    }

    struct TestCaseTest;

    impl TestCaseTest {
        fn test_template_method(&mut self) {
            let mut test = TestCase::new(WasRun::new(), WasRun::test_method);
            test.run();
            assert_eq!("set_up test_method tear_down ", test.fixture.log);
        }
    }

    impl Fixture for TestCaseTest {}

    #[test]
    fn run_tests() {
        TestCase::new(TestCaseTest, TestCaseTest::test_template_method).run();
    }
}
