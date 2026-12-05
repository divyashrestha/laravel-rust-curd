# Architecture Documentation

## Tech Stack

| Layer | Technology | Version | Notes |
|-------|------------|---------|-------|
| **Runtime** | Rust | 1.99 (MSRV) | Edition 2024 |
| **Web Framework** | Laravel for Rust (laravel-rust) | 0.1.x | Built on Axum |
| **Database ORM** | laravel-rust-database | 0.1.x | SQLx-based, migrations + models |
| **Cache** | Redis / Database | — | Config-driven (`CACHE_STORE`) |
| **Queue** | Database / Redis / SQS | — | Config-driven (`QUEUE_CONNECTION`) |
| **Session** | Database (sessions table) | — | Config-driven (`SESSION_DRIVER`) |
| **Auth** | Session-based (`model::Users<User>`) | — | Built-in Laravel auth |
| **Frontend** | React + Inertia.js v3 | React 19.3, Inertia 3.8 | TypeScript + TailwindCSS 4.3 |
| **Build Tool** | Vite Plus (vp) | 1.8.0 | VoidZero Vite core |
| **Allocator** | mimalloc | 0.1 | Global allocator for server workloads |
| **Observability** | Sentry (optional) | — | Via `SENTRY_DSN` env |
| **Broadcast** | Log / Reverb | — | `BROADCAST_CONNECTION` configurable |
| **Mail** | Log / Resend | — | `MAIL_MAILER` configurable |
| **Filesystem** | Local / S3 | — | `FILESYSTEM_DISK` configurable |

## Caching Layer

- **Default Store**: Database (`cache` table) — see `CACHE_STORE=database` in `.env.example`
- **Redis Cache DB**: `REDIS_CACHE_DB=1` (separate from queue/broadcast)
- **Lock Table**: `cache_locks` table (database-backed)
- **TTL**: Default `SESSION_LIFETIME=120` minutes

## Queue Layer

- **Default Connection**: Database (`jobs` table) — see `QUEUE_CONNECTION=database`
- **Failed Jobs Table**: `failed_jobs`
- **Redis Queue**: Available via `REDIS_QUEUE_CONNECTION`
- **SQS**: Available via `SQS_QUEUE` with `SQS_PREFIX`/`SQS_SUFFIX`

## Authentication Mechanism

- **Guard**: Session-based authentication using `model::Users<User>`
- **User Model**: `src/models/user.rs` implements `Authenticatable`
- **Session Table**: `sessions` with `user_id` FK, `last_activity` index
- **Password Hashing**: `PasswordHash` (bcrypt, `BCRYPT_ROUNDS=12`)
- **Remember Token**: Supported via `remember_token` column

## External Integrations

| Service | Config Keys | Status |
|---------|-------------|--------|
| **Sentry** | `SENTRY_DSN`, OTEL env vars | Optional |
| **Reverb (WebSocket)** | `REVERB_APP_ID`, `REVERB_APP_KEY`, `REVERB_APP_SECRET`, `REVERB_HOST`, `REVERB_PORT` | Optional |
| **Resend (Email)** | `RESEND_API_KEY` | Optional |
| **SMS (Telnyx)** | `TELNYX_KEY`, `TELNYX_MESSAGING_PROFILE_ID` | Optional |
| **Slack** | `SLACK_BOT_TOKEN`, `SLACK_SIGNING_SECRET` | Optional |
| **AWS S3** | `AWS_ACCESS_KEY_ID`, `AWS_SECRET_ACCESS_KEY`, `AWS_BUCKET`, `AWS_DEFAULT_REGION`, `AWS_USE_PATH_STYLE_ENDPOINT` | Optional |
| **SQS** | `SQS_PREFIX`, `SQS_QUEUE`, `SQS_SUFFIX` | Optional |

## Request-to-Database Data Flow

```
HTTP Request
    │
    ▼
┌─────────────────────────────────────┐
│ Axum Router (laravel-rust-http)     │
│  - Routes defined in src/routes/    │
└─────────────────────────────────────┘
    │
    ▼
┌─────────────────────────────────────┐
│ Middleware Stack                    │
│  - PreventRequestForgery (CSRF)     │
│  - HandleInertiaRequests (Inertia)  │
│  - Session middleware (auth)        │
└─────────────────────────────────────┘
    │
    ▼
┌─────────────────────────────────────┐
│ Handler (src/http/handlers/*)       │
│  - Extract params, query, body      │
│  - Authorization via Policies       │
│  - Business logic                   │
└─────────────────────────────────────┘
    │
    ▼
┌─────────────────────────────────────┐
│ Model Layer (src/models/*)          │
│  - Typed queries (QueryBuilder)     │
│  - Relationships (BelongsTo, etc.)  │
│  - Factories for testing            │
└─────────────────────────────────────┘
    │
    ▼
┌─────────────────────────────────────┐
│ Database (SQLx)                     │
│  - SQLite (dev) / PostgreSQL (prod) │
│  - Migrations in database/migrations│
│  - Schema in database/schema        │
└─────────────────────────────────────┘
```

## Application Bootstrap

1. **`main.rs`** → Sets global allocator (mimalloc) → calls `app::configure().run()`
2. **`app.rs`** → `Application::configure()` with:
   - Migrations from `database/migrations`
   - Schema from `database/schema`
   - Auth: `session::<model::Users<User>>()`
   - Routing: web, api, channels, health
   - Middleware: Inertia + example middleware
   - Boot hook: `ensure_sqlite_file()` for dev
3. **`lib.rs`** → Re-exports all modules (`config`, `events`, `http`, `models`, `routes`, `seeders`, `testing`)

## Development vs Production

| Aspect | Development | Production |
|--------|-------------|------------|
| Database | SQLite (`sqlite://storage/app/database.sqlite`) | PostgreSQL |
| Cache | Database | Redis recommended |
| Queue | Database | Redis / SQS recommended |
| Mail | Log | Resend / SMTP |
| Broadcast | Log | Reverb / Pusher |
| Frontend | Vite dev server (`npm run dev:vite`) | Built assets (`npm run build`) |
| SSR | Disabled (`INERTIA_SSR=false`) | Optional (`npm run build:ssr`) |

## Key Conventions

- **Migrations**: Forward-only, timestamped (`YYYY_MM_DD_HHMMSS_description.rs`)
- **Models**: Single file per model with factory + policy inline
- **Handlers**: Resource-oriented (index, show, store, update, destroy)
- **Routes**: Split by domain (`web.rs`, `api.rs`, `channels.rs`)
- **Config**: Struct-based with `#[config::section]` attribute
- **Events/Listeners**: Auto-discovered via `#[listener]` attribute