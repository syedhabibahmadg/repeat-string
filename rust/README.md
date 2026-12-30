# repeat-string-port

Rust port of [repeat-string 1.6.1](https://github.com/jonschlinkert/repeat-string/tree/3914965fe08212b60cdbb32ab83ef5f8b1d5df47).
Call `repeat_string_port::repeat("ab", 3)` to get `ababab`.
The Rust API uses UTF-8 strings and nonnegative integer counts.

Run `cargo test --locked --offline`. See [LICENSE](LICENSE) for attribution.
