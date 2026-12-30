/// Returns the UTF-8 input repeated count times.
pub fn repeat(input: &str, count: usize) -> String {
    input.repeat(count)
}

#[cfg(test)]
mod tests {
    use super::repeat;

    #[test]
    fn matches_upstream() {
        for row in include_str!("fixtures.txt").lines() {
            let (count, fields) = row.split_once('|').unwrap();
            let (input, expected) = fields.split_once('|').unwrap();
            assert_eq!(repeat(input, count.parse().unwrap()), expected);
        }
    }
}
