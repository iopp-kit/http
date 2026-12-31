# http

HTTP **session** protocol kit (tier 2a). Crate name on crates.io workspace: **`http-kit`**; library import: **`http`**.

Matches the blueprint **transport** vs **integration** split. Public API stays flat (`use http::{HttpClient, TransferDirection, …}`).

```text
src/
├── transport/                         # session I/O policy
├── integration/
│   └── client/                        # operation, pagination, settings, HttpClient, auth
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