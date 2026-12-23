use std::panic::{AssertUnwindSafe, catch_unwind};

pub trait Test {
    fn run(&mut self, result: &mut TestResult);
}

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
}

impl<T: Fixture> Test for TestCase<T> {
    fn run(&mut self, result: &mut TestResult) {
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

#[derive(Default)]
pub struct TestSuite {
    tests: Vec<Box<dyn Test>>,
}

impl TestSuite {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, test: impl Test + 'static) {
        self.tests.push(Box::new(test));
    }
}

impl Test for TestSuite {
    fn run(&mut self, result: &mut TestResult) {
        for test in &mut self.tests {
            test.run(result);
        }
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

    #[derive(Default)]
    struct TestCaseTest {
        result: TestResult,
    }

    impl TestCaseTest {
        fn test_template_method(&mut self) {
            let mut test = TestCase::new(WasRun::new(), WasRun::test_method);
            test.run(&mut self.result);
            assert_eq!("set_up test_method tear_down ", test.fixture.log);
        }

        fn test_result(&mut self) {
            let mut test = TestCase::new(WasRun::new(), WasRun::test_method);
            test.run(&mut self.result);
            assert_eq!("1 run, 0 failed", self.result.summary());
        }

        fn test_failed_result_formatting(&mut self) {
            self.result.test_started();
            self.result.test_failed();
            assert_eq!("1 run, 1 failed", self.result.summary());
        }

        fn test_failed_result(&mut self) {
            let mut test = TestCase::new(WasRun::new(), WasRun::test_broken_method);
            test.run(&mut self.result);
            assert_eq!("1 run, 1 failed", self.result.summary(),);
        }

        fn test_suite(&mut self) {
            let mut suite = TestSuite::new();
            suite.add(TestCase::new(WasRun::new(), WasRun::test_method));
            suite.add(TestCase::new(WasRun::new(), WasRun::test_broken_method));
            suite.run(&mut self.result);
            assert_eq!("2 run, 1 failed", self.result.summary());
        }
    }

    impl Fixture for TestCaseTest {
        fn set_up(&mut self) {
            self.result = TestResult::new();
        }
    }

    #[test]
    fn run_tests() {
        let mut suite = TestSuite::new();
        suite.add(TestCase::new(
            TestCaseTest::default(),
            TestCaseTest::test_template_method,
        ));
        suite.add(TestCase::new(
            TestCaseTest::default(),
            TestCaseTest::test_result,
        ));
        suite.add(TestCase::new(
            TestCaseTest::default(),
            TestCaseTest::test_failed_result_formatting,
        ));
        suite.add(TestCase::new(
            TestCaseTest::default(),
            TestCaseTest::test_failed_result,
        ));
        suite.add(TestCase::new(
            TestCaseTest::default(),
            TestCaseTest::test_suite,
        ));
        let mut result = TestResult::new();
        suite.run(&mut result);
        println!("{}", result.summary());
        assert_eq!("5 run, 0 failed", result.summary());
    }
}
