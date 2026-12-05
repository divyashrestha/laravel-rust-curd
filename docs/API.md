# API Documentation

## Base URL

- **Development**: `http://localhost:8000`
- **API Prefix**: `/api` (defined in `src/routes/api.rs`)

---

## Web Routes (Inertia + Session Auth)

| Method | Path | Handler | Middleware | Auth | Description |
|--------|------|---------|------------|------|-------------|
| GET | `/` | `welcome::show` | `web` (session, CSRF, Inertia) | Optional | Welcome page (Inertia React) |
| GET | `/*` (fallback) | 404 | `web` without CSRF | Optional | SPA fallback for client-side routing |

**Middleware Stack (`web` group in `src/app.rs`):**
1. Session middleware (from `auth.session::<model::Users<User>>()`)
2. `PreventRequestForgery` (CSRF protection)
3. `HandleInertiaRequests` (Inertia shared props + error page)

**Shared Inertia Props (from `HandleInertiaRequests.share()`):**
```json
{
  "name": "Laravel",  // from config app.name
  "status": "string | null"  // session flash "status" message
}
```

**Error Page:** `Error` component (`resources/js/pages/Error.tsx`)

---

## API Routes (Stateless)

| Method | Path | Handler | Middleware | Auth | Description |
|--------|------|---------|------------|------|-------------|
| GET | `/api/version` | inline closure | `api` (none by default) | No | Returns Laravel version |
| GET | `/api/*` (fallback) | 404 | `api` | No | JSON 404 response |

**Response (`/api/version`):**
```json
{
  "laravel": "0.1.x"
}
```

**Error Response (404):**
```json
{
  "message": "Not Found"
}
```

---

## Broadcast Channels (WebSocket)

| Channel | Type | Auth | Authorization | Description |
|---------|------|------|---------------|-------------|
| `example-channel` | Private | Required | Always allows (`async || true`) | Example private channel |

**Defined in:** `src/routes/channels.rs`

**Connection Config (`.env.example`):**
- `BROADCAST_CONNECTION=log` (development)
- `REVERB_APP_ID`, `REVERB_APP_KEY`, `REVERB_APP_SECRET`, `REVERB_HOST`, `REVERB_PORT` (production)

---

## Health Check

| Method | Path | Handler | Auth | Description |
|--------|------|---------|------|-------------|
| GET | `/up` | Built-in | No | Health check endpoint (added via `.health("/up")` in `app.rs`) |

---

## Request/Response Patterns

### Inertia Page Response
All web routes return `Page` (Inertia response):
```rust
inertia::render("ComponentName", props! { key => value })
```

### JSON API Response
API routes return `Json<serde_json::Value>`:
```rust
Json(json!({ "key": "value" }))
```

### Error Responses
- **404**: `laravel::abort(404)` — returns HTML for web, JSON for API
- **401/403**: Handled by auth middleware / policies (not yet implemented in routes)
- **500**: Default error handling

---

## Validation Rules

**No validation rules currently implemented in routes.**

The codebase has validation infrastructure available (see `src/http/handlers/mod.rs` imports and `laravel::input` attribute) but no handlers use `Valid<T>` or `Query<T>` yet.

### Available Validation Patterns (from framework)
```rust
#[laravel::input]
#[validate(authenticated)]  // Requires authenticated user
pub struct MyInput {
    #[validate(required, max_length(255))]
    pub name: String,
    
    #[validate(required, email)]
    pub email: String,
}
```

---

## Authentication Requirements

| Route Group | Auth Required | Guard | Session Driver |
|-------------|---------------|-------|----------------|
| `web` (`/`) | Optional | `model::Users<User>` | Database (`sessions` table) |
| `api` (`/api/*`) | No | None | N/A |
| `channels` | Yes (private) | Session | Database |

**User Model:** `src/models/user.rs` implements `Authenticatable` with:
- `id: u64`
- `email: String` (unique)
- `password: PasswordHash` (bcrypt)
- `email_verified_at: Option<Timestamp>`
- `remember_token: Option<RememberToken>`

---

## CORS Configuration

**File:** `src/config/cors.rs` (exists but not shown in exploration — inferred from `src/config/mod.rs`)

**Defaults (Laravel for Rust):**
- Allowed origins: `APP_URL` from config
- Allowed methods: GET, POST, PUT, PATCH, DELETE, OPTIONS
- Allowed headers: `Content-Type`, `Authorization`, `X-Requested-With`, `X-XSRF-TOKEN`
- Credentials: true (for session auth)

---

## Rate Limiting

**Not currently configured.**

Available via Laravel for Rust's rate limiter middleware (would be added to route groups in `app.rs`).

---

## File References

| File | Purpose |
|------|---------|
| `src/routes/web.rs` | Web routes (Inertia pages) |
| `src/routes/api.rs` | API routes (JSON) |
| `src/routes/channels.rs` | Broadcast channels |
| `src/app.rs` | Route registration + middleware config |
| `src/http/middleware/handle_inertia_requests.rs` | Inertia shared props |
| `src/http/handlers/welcome.rs` | Welcome page handler |
| `src/models/user.rs` | User model (auth) |
| `resources/js/pages/Welcome.tsx` | Welcome page component |
| `resources/js/pages/Error.tsx` | Error page component |