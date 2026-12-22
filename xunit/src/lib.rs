pub trait Fixture {
    fn set_up(&mut self) {}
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
        (self.method)(&mut self.fixture)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct WasRun {
        was_run: bool,
        was_set_up: bool,
    }

    impl WasRun {
        fn new() -> Self {
            Self {
                was_run: false,
                was_set_up: false,
            }
        }

        fn test_method(&mut self) {
            self.was_run = true;
        }
    }

    impl Fixture for WasRun {
        fn set_up(&mut self) {
            self.was_run = false;
            self.was_set_up = true;
        }
    }

    struct TestCaseTest {
        test: TestCase<WasRun>,
    }

    impl TestCaseTest {
        fn new() -> Self {
            Self {
                test: TestCase::new(WasRun::new(), WasRun::test_method),
            }
        }

        fn test_running(&mut self) {
            self.test.run();
            assert!(self.test.fixture.was_run);
        }

        fn test_set_up(&mut self) {
            self.test.run();
            assert!(self.test.fixture.was_set_up);
        }
    }

    impl Fixture for TestCaseTest {
        fn set_up(&mut self) {
            self.test = TestCase::new(WasRun::new(), WasRun::test_method);
        }
    }

    #[test]
    fn run_tests() {
        TestCase::new(TestCaseTest::new(), TestCaseTest::test_running).run();
        TestCase::new(TestCaseTest::new(), TestCaseTest::test_set_up).run();
    }
}
