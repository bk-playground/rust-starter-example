# rust-starter-example

A small asynchronous HTTP GET CLI.

```sh
cargo run -- https://example.com
```

Tracing is enabled at `debug` level by default. Set `RUST_LOG` to change it:

```sh
RUST_LOG=info cargo run -- https://example.com
```
