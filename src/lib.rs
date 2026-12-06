#[macro_export]
macro_rules! exec_time {
    ($expr:expr) => {{
        let start = ::std::time::Instant::now();
        let result = $expr;
        (result, start.elapsed())
    }};
}
