# Product Requirements Document (Reverse-Engineered)

## User Roles

Based on the codebase, the following user roles exist:

| Role | Implementation | Permissions |
|------|----------------|-------------|
| **Guest** | Unauthenticated users | Access public routes (`/`, `/api/version`), view welcome page |
| **Authenticated User** | Session-based auth via `model::Users<User>` | Access authenticated routes, CSRF protection, Inertia SSR |
| **Admin** | Not explicitly implemented in code | Referenced in `AdminPolicy` (see `src/http/handlers/admin.rs`) but no role column on users table |

**Note**: The `users` table has no `role_id` or `role` column. Admin functionality is referenced in handlers (`AdminPolicy::manage_users`, `AdminPolicy::assign_roles`) but the authorization logic is not fully implemented. This appears to be a **stub/placeholder** for future implementation.

---

## Implemented Features

### ✅ Core Infrastructure

| Feature | Status | Evidence |
|---------|--------|----------|
| Rust backend with Axum | [x] | `Cargo.toml` depends on `laravel-rust` |
| SQLite database (dev) | [x] | `.env.example` + `config/database.rs` |
| PostgreSQL support | [x] | `config/database.rs` has postgres connection |
| Database migrations | [x] | `database/migrations/*.rs` (3 migrations) |
| Schema builder | [x] | Migration files use `table.*` macros |
| Session management | [x] | `sessions` table + `SESSION_DRIVER=database` |
| CSRF protection | [x] | `PreventRequestForgery` middleware on web routes |
| Health check endpoint | [x] | `.health("/up")` in `app.rs` |
| Mimalloc allocator | [x] | `main.rs` global allocator |

### ✅ Authentication

| Feature | Status | Evidence |
|---------|--------|----------|
| User registration | [ ] | No register handler/route found |
| User login | [ ] | No login handler/route found |
| User logout | [ ] | No logout handler/route found |
| Password hashing | [x] | `PasswordHash` in User model, `BCRYPT_ROUNDS=12` |
| Email verification | [ ] | `email_verified_at` column exists but no verification flow |
| Remember me | [x] | `remember_token` column + `RememberToken` in model |
| Session-based auth | [x] | `auth.session::<model::Users<User>>()` in `app.rs` |
| Auth middleware | [x] | Session middleware implied by auth config |

### ✅ Authorization (Policies)

| Feature | Status | Evidence |
|---------|--------|----------|
| Policy trait | [x] | `AdminPolicy`, `CommentPolicy` referenced in handlers |
| `AdminPolicy::manage_users` | [x] | Used in `admin::index`, `admin::show`, `admin::destroy` |
| `AdminPolicy::assign_roles` | [x] | Used in `admin::update_role` |
| `CommentPolicy::approve` | [x] | Used in `admin/comments.rs` |
| User ownership checks | [ ] | Referenced but not implemented |

### ✅ Routing

| Route | Method | Handler | Auth | Status |
|-------|--------|---------|------|--------|
| `/` | GET | `welcome::show` | No | [x] |
| `/api/version` | GET | inline | No | [x] |
| `/up` | GET | Health check | No | [x] |
| Broadcast channels | WS | `example-channel` | Private | [x] |
| Admin users CRUD | GET/POST/PUT/DELETE | `admin::*` | Yes | [x] stub |
| Admin comments | GET | `admin/comments::index` | Yes | [x] stub |

### ✅ Frontend (Inertia + React)

| Feature | Status | Evidence |
|---------|--------|----------|
| Inertia.js v3 | [x] | `@inertiajs/react` ^3.8.0, `HandleInertiaRequests` middleware |
| React 19 | [x] | `react` ^19.3.0 |
| TypeScript | [x] | `typescript` ^5.9.3, `.tsx` files |
| TailwindCSS 4 | [x] | `tailwindcss` ^4.3.3, `@tailwindcss/vite` |
| Vite Plus | [x] | `vite-plus` 1.8.0, `vp` commands |
| SSR support | [ ] | `INERTIA_SSR=false`, `build:ssr` script exists but disabled |
| Welcome page | [x] | `Welcome.tsx` with WebGPU terrain |
| Error page | [x] | `Error.tsx` component |
| Shared props | [x] | `laravelVersion` passed to Welcome page |

### ✅ Console Commands

| Command | Status | Evidence |
|---------|--------|----------|
| `inspire` | [x] | `src/console/inspire.rs`, scheduled hourly |
| `queue:work` | [x] | `npm run dev:queue` runs it |
| `migrate` | [x] | Standard Laravel command (via `laravel` CLI) |
| `route:list` | [x] | Standard Laravel command |

### ✅ Scheduling

| Task | Schedule | Status |
|------|----------|--------|
| `inspire` command | Hourly | [x] |

### ✅ Events & Broadcasting

| Feature | Status | Evidence |
|---------|--------|----------|
| Event definitions | [x] | `ExampleEvent` in `src/events/mod.rs` |
| Broadcast channels | [x] | `private("example-channel")` in `routes/channels.rs` |
| Listener auto-discovery | [x] | `src/listeners/mod.rs` note |
| Reverb/Pusher | [ ] | Config exists but `BROADCAST_CONNECTION=log` |

### ✅ Queue & Jobs

| Feature | Status | Evidence |
|---------|--------|----------|
| Database queue | [x] | `QUEUE_CONNECTION=database`, `jobs` table |
| Failed jobs table | [x] | `failed_jobs` table from migration |
| Redis queue | [ ] | Config exists (`REDIS_QUEUE_CONNECTION`) |
| SQS queue | [ ] | Config exists (`SQS_QUEUE`) |
| Job processing | [x] | `cargo run -- queue:work` in dev scripts |

### ✅ Caching

| Feature | Status | Evidence |
|---------|--------|----------|
| Database cache | [x] | `CACHE_STORE=database`, `cache` table |
| Redis cache | [ ] | Config exists (`REDIS_CACHE_DB=1`) |
| Cache locks | [x] | `cache_locks` table |

### ✅ Testing

| Feature | Status | Evidence |
|---------|--------|----------|
| Feature tests | [x] | `tests/api.rs`, `tests/welcome.rs` |
| `#[laravel::test]` macro | [x] | Used in test files |
| HTTP test helpers | [x] | `app.get()`, `.assert_ok()`, `.assert_json()` |

---

## Missing / Incomplete Features (TODOs)

### 🔴 High Priority - Core Auth Flow

| Feature | Status | Notes |
|---------|--------|-------|
| User registration | [ ] | No routes, handlers, or views |
| User login | [ ] | No routes, handlers, or views |
| User logout | [ ] | No routes, handlers, or views |
| Password reset | [ ] | No token table, no flow |
| Email verification | [ ] | Column exists but no flow |
| Role/permission system | [ ] | AdminPolicy referenced but no role column on users |

### 🟡 Medium Priority - Admin Panel

| Feature | Status | Notes |
|---------|--------|-------|
| Admin user management UI | [ ] | Handlers exist but no React pages |
| Admin dashboard | [ ] | No page components |
| Role assignment UI | [ ] | `update_role` handler exists but no role column |

### 🟡 Medium Priority - API

| Feature | Status | Notes |
|---------|--------|-------|
| RESTful resource routes | [ ] | Only `/api/version` implemented |
| API authentication | [ ] | No token/sanctum implementation |
| API rate limiting | [ ] | Not configured |

### 🟢 Low Priority - Enhancements

| Feature | Status | Notes |
|---------|--------|-------|
| File uploads | [ ] | Filesystem config exists but no handlers |
| Full-text search | [ ] | No search implementation |
| Notifications | [ ] | Config exists (mail, SMS, Slack) but no implementation |
| WebSocket real-time | [ ] | Broadcast channel defined but no frontend consumption |
| SSR | [ ] | Disabled, build script exists |

---

## Data Flow Summary

### Current Authenticated Flow (Placeholder)

```
1. User visits / (GET)
   └─→ welcome::show() returns Inertia page with laravelVersion prop
   └─→ Welcome.tsx renders with WebGPU terrain

2. User visits /api/version (GET)
   └─→ Returns JSON { "laravel": "0.1.x" }

3. WebSocket connection to example-channel
   └─→ Private channel, always allows (returns true)
```

### Intended Admin Flow (Not Fully Implemented)

```
1. Authenticated admin visits /admin/users
   └─→ admin::index() checks AdminPolicy::manage_users
   └─→ Returns user list as JSON

2. Admin updates user role
   └─→ admin::update_role() checks AdminPolicy::assign_roles
   └─→ Updates user.role_id (column doesn't exist!)
```

---

## Environment-Specific Behavior

| Feature | Development | Production |
|---------|-------------|------------|
| Database | SQLite (file) | PostgreSQL |
| Cache | Database | Redis |
| Queue | Database | Redis/SQS |
| Mail | Log | Resend/SMTP |
| Broadcast | Log | Reverb |
| Frontend | Vite dev server | Built assets |
| SSR | Disabled | Optional |

---

## Known Issues / Technical Debt

1. **No role column on users** — AdminPolicy checks roles but schema doesn't support it
2. **No authentication UI** — Cannot actually log in/out/register
3. **Empty schema directory** — `database/schema/` only has `.gitkeep`
4. **Minimal seeder** — Only creates one test user
5. **No validation layer visible** — No `Valid<T>` usage in current handlers
6. **ExampleEvent unused** — Defined but never fired/handled
7. **example_middleware no-op** — Passes through without logic