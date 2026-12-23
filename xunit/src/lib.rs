use std::panic::{AssertUnwindSafe, catch_unwind};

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

    pub fn run(&mut self) -> TestResult {
        let mut result = TestResult::new();
        result.test_started();
        self.fixture.set_up();

        if catch_unwind(AssertUnwindSafe(|| {
            (self.method)(&mut self.fixture);
        }))
        .is_err()
        {
            result.test_failed();
        }

        self.fixture.tear_down();
        result
    }
}

#[derive(Default)]
pub struct TestResult {
    run_count: usize,
    error_count: usize,
}

impl TestResult {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn test_started(&mut self) {
        self.run_count += 1;
    }

    pub fn test_failed(&mut self) {
        self.error_count += 1;
    }

    pub fn summary(&self) -> String {
        format!("{} run, {} failed", self.run_count, self.error_count)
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
            Self { log: String::new() }
        }

        fn test_method(&mut self) {
            self.log.push_str("test_method ");
        }

        fn test_broken_method(&mut self) {
            panic!("broken");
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

        fn test_result(&mut self) {
            let mut test = TestCase::new(WasRun::new(), WasRun::test_method);
            let result = test.run();
            assert_eq!("1 run, 0 failed", result.summary());
        }

        fn test_failed_result_formatting(&mut self) {
            let mut result = TestResult::new();
            result.test_started();
            result.test_failed();
            assert_eq!("1 run, 1 failed", result.summary());
        }

        fn test_failed_result(&mut self) {
            let mut test = TestCase::new(WasRun::new(), WasRun::test_broken_method);
            let result = test.run();
            assert_eq!("1 run, 1 failed", result.summary(),);
        }
    }

    impl Fixture for TestCaseTest {}

    #[test]
    fn run_tests() {
        TestCase::new(TestCaseTest, TestCaseTest::test_template_method).run();
        TestCase::new(TestCaseTest, TestCaseTest::test_result).run();
        TestCase::new(TestCaseTest, TestCaseTest::test_failed_result_formatting).run();
        TestCase::new(TestCaseTest, TestCaseTest::test_failed_result).run();
    }
}
