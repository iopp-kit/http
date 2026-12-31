# http

HTTP **session** protocol kit (tier 2a). Crate name on crates.io workspace: **`http-kit`**; library import: **`http`**.

The crate root re-exports transport policy and the HTTP client (`use http::{HttpClient, IntegrationError, …}`). Source layout matches blueprint layers:

```text
src/
├── transport/    # errors, retry, circuit, rate limits, gates, settings, direction
├── client/       # reqwest blocking/async factory + request pipeline
├── pagination/   # cursor, offset, page_token, link header
└── lib.rs
```

Python integration mechanisms (outbox, inbox, scaffold) live in [`iopp-kit/iopp_py`](https://github.com/iopp-kit/iopp_py) (`import iopp_py`). Message-family architecture lives in [`kernel`](https://github.com/iopp-kit/kernel).

```bash
git clone https://github.com/iopp-kit/http.git
```

Monorepo: `packages/http` in [iopp-kit/project](https://github.com/iopp-kit/project).

```bash
cargo test -p http-kit
```