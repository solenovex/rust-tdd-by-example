pub struct TestCase<T> {
    pub fixture: T,
    method: fn(&mut T),
}

impl<T> TestCase<T> {
    pub fn new(fixture: T, method: fn(&mut T)) -> Self {
        Self { fixture, method }
    }

    pub fn run(&mut self) {
        (self.method)(&mut self.fixture)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct WasRun {
        was_run: bool,
    }

    impl WasRun {
        fn new() -> Self {
            Self { was_run: false }
        }

        fn test_method(&mut self) {
            self.was_run = true;
        }
    }

    struct TestCaseTest;
    
    impl TestCaseTest {
        fn test_running(&mut self) {
            let mut test = TestCase::new(WasRun::new(), WasRun::test_method);
            assert!(!test.fixture.was_run);
            test.run();
            assert!(test.fixture.was_run);
        }
    }

    #[test]
    fn run_tests() {
        TestCase::new(TestCaseTest, TestCaseTest::test_running).run();
    }
}
