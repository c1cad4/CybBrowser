[**◈ C1CAD4**](https://github.com/c1cad4)　/　`NETWORK`　/　`RUST`

# CybBrowser

**Load a document through a bounded Rust browser runtime.**

The demo navigates to `https://example.org` and polls for browser events. Pass a URL after `--` to change the destination. Remote documents require network access.

```sh
cargo test --locked
cargo run --locked --example demo
```

---

[Demo](examples/demo.rs) · [Source](src/) · [Integration](docs/ECOSYSTEM.md) · [License](LICENSE)
