# Testing Documentation

Based on actual test files, package.json scripts, Cargo.toml, and CI configuration.

---

## Test Commands

### Rust (Backend)

| Command | Description | Source |
|---------|-------------|--------|
| `cargo test` | Run all tests | `package.json` / CI |
| `cargo test <filter>` | Run tests matching filter (e.g., `cargo test posts`) | `AGENTS.md` |
| `cargo test -- --nocapture` | Show stdout/stderr | Standard |
| `cargo test --lib` | Library tests only | Standard |
| `cargo test --test api` | Run specific test file | Standard |

### Frontend (TypeScript/React)

| Command | Description | Source |
|---------|-------------|--------|
| `npm run types:check` | TypeScript type checking (`tsc --noEmit`) | `package.json` |
| `npm run check` | Lint + format check (`vp check`) | `package.json` |
| `npm run check:fix` | Auto-fix lint/format (`vp check --fix`) | `package.json` |
| `npm run build` | Production build (`vp build`) | `package.json` |
| `npm run build:ssr` | SSR build | `package.json` |

### Combined (Development)

| Command | Description | Source |
|---------|-------------|--------|
| `npm run dev` | Start all dev servers (concurrently) | `package.json` |
| `npm run dev:server` | Rust server with nodemon | `package.json` |
| `npm run dev:queue` | Queue worker with nodemon | `package.json` |
| `npm run dev:vite` | Vite dev server | `package.json` |

---

## Lint & Format Commands

### Rust

| Command | Description | CI |
|---------|-------------|----|
| `cargo fmt --check` | Check formatting | ✅ |
| `cargo fmt` | Auto-format | Local |
| `cargo clippy --all-targets -- -D warnings` | Lint (deny warnings) | ✅ |

### Frontend

| Command | Description | CI |
|---------|-------------|----|
| `npm run types:check` | TypeScript compile check | ✅ |
| `npm run check` | Lint + format check | ✅ |
| `npm run check:fix` | Auto-fix | Local |

---

## Test Structure

### Test Files Location

```
tests/
├── api.rs          # API endpoint tests
└── welcome.rs      # Welcome page tests
```

### Test Framework

- **Attribute**: `#[laravel::test]` — Marks async test functions
- **Test Application**: `app: Application` injected automatically
- **HTTP Client**: `app.get()`, `app.post()`, etc.
- **Assertions**: `.await.assert_ok()`, `.assert_json()`, etc.

### Current Test Coverage

#### `tests/welcome.rs`
```rust
#[laravel::test]
async fn the_welcome_page_renders(app: Application) {
    app.get("/").await.assert_ok();
}
```
- **Tests**: 1
- **Covers**: GET `/` returns 200 OK
- **Type**: Feature/integration test

#### `tests/api.rs`
```rust
#[laravel::test]
async fn the_api_reports_laravels_version(app: Application) {
    app.get("/api/version")
        .await
        .assert_ok()
        .assert_json(json!({ "laravel": laravel::VERSION }));
}
```
- **Tests**: 1
- **Covers**: GET `/api/version` returns 200 + correct JSON
- **Type**: Feature/integration test

**Total Tests: 2**

---

## Test Utilities Available (Framework)

From `laravel::testing::prelude::*`:

| Utility | Description |
|---------|-------------|
| `app.get(url)` | GET request |
| `app.post(url, body)` | POST request |
| `app.put(url, body)` | PUT request |
| `app.patch(url, body)` | PATCH request |
| `app.delete(url)` | DELETE request |
| `.await.assert_ok()` | Assert 2xx status |
| `.assert_status(code)` | Assert specific status |
| `.assert_json(value)` | Assert JSON response |
| `.assert_see(text)` | Assert text in response |
| `.assert_dont_see(text)` | Assert text not in response |
| `.assert_session_has(key)` | Assert session data |
| `.assert_session_missing(key)` | Assert no session data |

### Subsystem Fakes (Available, Not Used)

| Fake | Purpose |
|------|---------|
| `queue::fake()` | Fake queue, assert jobs pushed |
| `mail::fake()` | Fake mailer, assert emails sent |
| `notification::fake()` | Fake notifications |
| `storage::fake()` | Fake filesystem |
| `event::fake()` | Fake event dispatch |

### Database Testing

| Feature | Status |
|---------|--------|
| Test database (SQLite in-memory) | [ ] Not configured |
| Migration runner in tests | [ ] Not shown |
| Factory usage in tests | [ ] Not used |
| Transaction rollback per test | [ ] Not shown |

---

## CI Pipeline (`.github/workflows/ci.yml`)

### Rust Job

```yaml
runs-on: ubuntu-latest
services:
  postgres:  # PostgreSQL 18 for testing
    image: postgres:18-alpine
    env:
      POSTGRES_PASSWORD: password
      POSTGRES_DB: laravel
env:
  DATABASE_URL: postgres://postgres:password@127.0.0.1:5432/laravel
steps:
  - cargo fmt --check
  - cargo clippy --all-targets -- -D warnings
  - cargo test
```

### Frontend Job

```yaml
runs-on: ubuntu-latest
steps:
  - npm ci
  - npm run types:check
  - npm run check
  - npm run build
```

### Concurrency

- Cancels in-progress runs on new PR pushes
- Runs on push to `main`, `master`, `0.x` branches and all PRs

---

## Test Configuration Files

| File | Purpose |
|------|---------|
| `Cargo.toml` | Test dependencies (`laravel-rust` with test features) |
| `.github/workflows/ci.yml` | CI pipeline definition |
| `package.json` | Frontend test/lint/build scripts |
| `tests/api.rs` | API tests |
| `tests/welcome.rs` | Web tests |

---

## What's NOT Tested (Gaps)

| Area | Status | Notes |
|------|--------|-------|
| Authentication flows | [ ] | No login/register/logout tests |
| Authorization policies | [ ] | AdminPolicy, CommentPolicy not tested |
| Validation rules | [ ] | No Valid<T> usage to test |
| Database operations | [ ] | No create/read/update/delete tests |
| Queue jobs | [ ] | No job dispatch/processing tests |
| Event listeners | [ ] | No event/listener tests |
| Scheduled tasks | [ ] | No schedule tests |
| Frontend components | [ ] | No React component tests (Vitest available) |
| E2E tests | [ ] | No Playwright/Cypress |
| API rate limiting | [ ] | Not implemented |
| File uploads | [ ] | Not implemented |
| WebSocket/broadcast | [ ] | Channel defined but not tested |

---

## Running Tests Locally

```bash
# All tests
cargo test

# Specific test file
cargo test --test api
cargo test --test welcome

# With output
cargo test -- --nocapture

# Filter by name
cargo test welcome

# Frontend typecheck only
npm run types:check

# Frontend lint only
npm run check

# Full CI simulation
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
npm run types:check && npm run check && npm run build
```

---

## Test Database

**CI uses PostgreSQL 18** (via GitHub Actions service container).

**Local development uses SQLite** (`.env.example`):
```env
DB_CONNECTION=sqlite
DATABASE_URL=sqlite://storage/app/database.sqlite
```

**No dedicated test database configuration found.** Tests likely use the same database as dev or a temporary SQLite file.

---

## Coverage Reporting

**Not configured.** No `cargo llvm-cov` or similar in CI.

---

## File References

| File | Purpose |
|------|---------|
| `tests/api.rs` | API tests |
| `tests/welcome.rs` | Web tests |
| `.github/workflows/ci.yml` | CI pipeline |
| `package.json` | Frontend scripts |
| `Cargo.toml` | Rust dependencies |
| `AGENTS.md` | Testing conventions |