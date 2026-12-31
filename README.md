# http

HTTP **session** protocol kit (tier 2a). Crate root exports client policy: timeouts, retries, rate limits, circuit breaking, error taxonomy, and pagination (`use http::{HttpClient, IntegrationError, …}`).

Python integration mechanisms (outbox, inbox, scaffold) live in [`iopp-kit/iopp_py`](https://github.com/iopp-kit/iopp_py) (`import iopp_http`). Message-family architecture lives in [`kernel`](https://github.com/iopp-kit/kernel).

```bash
git clone https://github.com/iopp-kit/http.git
```

Monorepo: `packages/http` in [iopp-kit/project](https://github.com/iopp-kit/project).