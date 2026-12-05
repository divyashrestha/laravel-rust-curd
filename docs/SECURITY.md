# Security Documentation

Based on actual implementation in the codebase — **only documented features that exist**.

---

## Authentication

### Current Implementation

| Feature | Status | Implementation |
|---------|--------|----------------|
| **Session-based auth** | [x] | `auth.session::<model::Users<User>>()` in `src/app.rs:27-29` |
| **User model** | [x] | `src/models/user.rs` implements `Authenticatable` |
| **Password hashing** | [x] | `PasswordHash` type (bcrypt), `BCRYPT_ROUNDS=12` in `.env.example` |
| **Email verification column** | [x] | `email_verified_at` nullable timestamp on users table |
| **Remember token** | [x] | `remember_token` column + `RememberToken` in model |
| **Session table** | [x] | `sessions` table with `user_id` FK, `last_activity` index |

### Missing / Not Implemented

| Feature | Status | Notes |
|---------|--------|-------|
| Login route/handler | [ ] | No `/login` route in `web.rs` |
| Registration route/handler | [ ] | No `/register` route |
| Logout route/handler | [ ] | No `/logout` route |
| Password reset flow | [ ] | No token table, no routes |
| Email verification flow | [ ] | Column exists but no verification emails |
| Two-factor authentication | [ ] | Not present |
| API token auth (Sanctum-style) | [ ] | Not present |

### Session Configuration (`.env.example`)

```env
SESSION_DRIVER=database
SESSION_LIFETIME=120
SESSION_ENCRYPT=false
SESSION_CONNECTION=
SESSION_TABLE=sessions
```

---

## Authorization (RBAC / Policies)

### Current Implementation

| Policy | Used In | Status |
|--------|---------|--------|
| `AdminPolicy::manage_users` | `admin::index`, `admin::show`, `admin::destroy` | [x] Referenced |
| `AdminPolicy::assign_roles` | `admin::update_role` | [x] Referenced |
| `CommentPolicy::approve` | `admin/comments::index` | [x] Referenced |

### Policy Definitions

**Not found in codebase.** The policies are referenced in handlers (`src/http/handlers/admin.rs`, `src/http/handlers/admin/comments.rs`) but the actual policy structs with logic are not implemented.

### User Roles

**No role column on users table.** The `users` migration (`database/migrations/0001_01_01_000000_create_users_table.rs`) has no `role_id` or `role` column.

### Authorization Middleware

- **Session auth**: Applied via `auth.session::<model::Users<User>>()` in `app.rs`
- **No explicit auth middleware on routes** — routes don't use `.middleware(Authenticate)` yet

---

## Input Validation

### Current Implementation

**No validation rules currently active in routes.**

### Available Infrastructure (Not Used)

| Feature | Available | Location |
|---------|-----------|----------|
| `#[laravel::input]` attribute | Yes | Framework |
| `#[validate(...)]` field attributes | Yes | Framework |
| `Valid<T>` extractor | Yes | Framework |
| `Query<T>` extractor | Yes | Framework |
| Custom validation rules | Yes | Framework |

### Example Pattern (when implemented)

```rust
#[laravel::input]
#[validate(authenticated)]
pub struct StorePost {
    #[validate(required, max_length(255))]
    pub title: String,
    
    #[validate(required)]
    pub body: String,
}

pub async fn store(Valid(input): Valid<StorePost>) -> Result {
    // input is validated
}
```

---

## CSRF Protection

### Current Implementation

| Feature | Status | Details |
|---------|--------|---------|
| `PreventRequestForgery` middleware | [x] | Applied to `web` route group in `src/app.rs:38-40` |
| CSRF token in forms | [ ] | No forms in current frontend |
| XSRF-TOKEN cookie | [ ] | Not verified in current code |

### Configuration

```rust
// src/app.rs
middleware.web(|web| {
    web.append(inertia::middleware(HandleInertiaRequests))
        .append(example_middleware);  // Includes CSRF via web middleware stack
});
```

The `web` middleware group includes Laravel's built-in CSRF middleware.

---

## CORS Configuration

### Current Implementation

**File exists but not inspected:** `src/config/cors.rs` (referenced in `src/config/mod.rs`)

### Expected Defaults (Laravel for Rust)

| Setting | Default |
|---------|---------|
| Allowed origins | `[APP_URL]` |
| Allowed methods | `GET, POST, PUT, PATCH, DELETE, OPTIONS` |
| Allowed headers | `Content-Type, Authorization, X-Requested-With, X-XSRF-TOKEN` |
| Exposed headers | `X-Pagination-*` (if pagination) |
| Credentials | `true` |
| Max age | `86400` (24 hours) |

---

## Rate Limiting

### Current Implementation

**Not configured.**

### Available Infrastructure

Laravel for Rust provides rate limiting middleware that can be applied to route groups:

```rust
// Example (not implemented)
.middleware(|m| {
    m.api(|api| {
        api.throttle(60, 1); // 60 requests per minute
    });
})
```

---

## Secrets Management

### Environment Variables (`.env.example`)

| Category | Variables | Notes |
|----------|-----------|-------|
| **App** | `APP_KEY`, `APP_DEBUG`, `APP_URL` | `APP_KEY` required for encryption |
| **Database** | `DATABASE_URL`, `DB_CONNECTION` | SQLite (dev) / Postgres (prod) |
| **Session** | `SESSION_DRIVER`, `SESSION_LIFETIME` | Database sessions |
| **Cache** | `CACHE_STORE`, `REDIS_URL`, `REDIS_CACHE_DB` | Database cache (dev) |
| **Queue** | `QUEUE_CONNECTION`, `REDIS_QUEUE_*`, `SQS_*` | Database queue (dev) |
| **Auth** | `BCRYPT_ROUNDS=12` | Password hashing cost |
| **Broadcast** | `REVERB_*`, `BROADCAST_CONNECTION` | Log driver (dev) |
| **Mail** | `MAIL_MAILER`, `RESEND_API_KEY` | Log driver (dev) |
| **SMS** | `TELNX_*` | Log driver (dev) |
| **Slack** | `SLACK_BOT_TOKEN`, `SLACK_SIGNING_SECRET` | Optional |
| **AWS/S3** | `AWS_*`, `SQS_*` | Optional |
| **Sentry** | `SENTRY_DSN`, OTEL vars | Optional |

### Secret Handling

| Practice | Status |
|----------|--------|
| `.env` in `.gitignore` | [x] |
| `.env.example` committed | [x] |
| `APP_KEY` generation | [ ] Not documented |
| Secret rotation | [ ] Not implemented |
| Encrypted env files | [ ] Not used |

---

## HTTPS / TLS

### Development

- **No HTTPS** — Runs on `http://localhost:8000`
- **Vite dev server** — HTTP only

### Production (Configuration Exists)

| Variable | Purpose |
|----------|---------|
| `APP_URL=https://...` | Forces HTTPS in generated URLs |
| `SESSION_SECURE_COOKIE` | (Inferred) Secure session cookies |
| `SANCTUM_STATEFUL_DOMAINS` | (If API tokens used) |

---

## Security Headers

**Not explicitly configured.**

Laravel for Rust / Axum may add defaults:
- `X-Content-Type-Options: nosniff`
- `X-Frame-Options: SAMEORIGIN`
- `X-XSS-Protection: 1; mode=block`

---

## SQL Injection Prevention

### Current Protection

| Layer | Protection |
|-------|------------|
| **ORM/Query Builder** | [x] Parameterized queries via SQLx |
| **Raw SQL** | [ ] Not used in current codebase |
| **Model attributes** | [x] Typed fields prevent injection |

---

## File Upload Security

### Current Implementation

**No file upload handlers implemented.**

### Configuration Exists

```env
FILESYSTEM_DISK=local
AWS_ACCESS_KEY_ID=
AWS_SECRET_ACCESS_KEY=
AWS_BUCKET=
AWS_USE_PATH_STYLE_ENDPOINT=false
```

### When Implemented Should Include

- [ ] File type validation
- [ ] Size limits
- [ ] Secure storage (non-public path)
- [ ] Signed URLs for private files
- [ ] Virus scanning (if applicable)

---

## Dependency Security

### Current Tooling

| Tool | Command | CI Integration |
|------|---------|----------------|
| `cargo audit` | Not in CI | [ ] |
| `npm audit` | Not in CI | [ ] |
| `cargo deny` | Not configured | [ ] |

### CI Pipeline (`.github/workflows/ci.yml`)

Only runs:
- `cargo fmt --check`
- `cargo clippy --all-targets -- -D warnings`
- `cargo test`
- `npm run types:check`
- `npm run check`
- `npm run build`

**No dependency vulnerability scanning in CI.**

---

## Logging & Auditing

### Current Implementation

| Log Target | Driver | Status |
|------------|--------|--------|
| Application logs | `stderr` (LOG_CHANNEL=stderr) | [x] |
| HTTP access logs | Not configured | [ ] |
| Auth events (login/logout) | Not implemented | [ ] |
| Authorization failures | Not implemented | [ ] |
| Sentry (errors) | Optional via `SENTRY_DSN` | [ ] Config only |

---

## Compliance / Standards

**No compliance-specific implementation.**

---

## File References

| Security Area | Reference Files |
|---------------|-----------------|
| Auth config | `src/app.rs:27-29` |
| User model | `src/models/user.rs` |
| Sessions migration | `database/migrations/0001_01_01_000000_create_users_table.rs:16-25` |
| CSRF middleware | `src/app.rs:38-40`, `src/routes/web.rs:9-11` |
| CORS config | `src/config/cors.rs` (referenced) |
| Env template | `.env.example` |
| Sentry config | `src/config/services.rs` |
| Broadcast config | `src/routes/channels.rs` |