# Project Structure Documentation

## Root Directory

```
/home/divya/Desktop/personal/rust/laravel-rust-curd/
├── .agents/                 # Agent/skill configurations
├── .cargo/                  # Cargo configuration
├── .github/                 # GitHub workflows (CI/CD)
├── database/                # Database migrations, schema, seeders
├── docs/                    # Documentation (this file)
├── node_modules/            # Node.js dependencies (not in git)
├── public/                  # Static assets (served directly)
├── resources/               # Frontend source (React, CSS, views)
├── src/                     # Rust backend source code
├── storage/                 # Runtime storage (logs, cache, SQLite DB)
├── target/                  # Rust build artifacts (not in git)
├── tests/                   # Integration tests
├── .env                     # Local environment (not in git)
├── .env.example             # Environment template
├── .gitignore               # Git ignore rules
├── .gitattributes           # Git attributes
├── AGENTS.md                # Agent instructions
├── Cargo.lock               # Cargo lockfile
├── Cargo.toml               # Cargo manifest
├── LICENSE.md               # License
├── package.json             # npm manifest
├── package-lock.json        # npm lockfile
├── README.md                # Project overview
├── rustfmt.toml             # Rust formatter config
├── tsconfig.json            # TypeScript config
└── vite.config.ts           # Vite config
```

## Backend Source (`src/`)

```
src/
├── app.rs                   # Application configuration & bootstrap
├── config/                  # Configuration modules
│   ├── cors.rs              # CORS configuration
│   ├── database.rs          # Database connections (SQLite + Postgres)
│   ├── mod.rs               # Config module exports
│   └── services.rs          # External services (Sentry)
├── console/                 # Console commands
│   ├── inspire.rs           # "inspire" command
│   └── mod.rs               # Schedule definitions
├── events/                  # Event definitions
│   └── mod.rs               # ExampleEvent
├── http/
│   ├── handlers/            # Request handlers (controllers)
│   │   ├── welcome.rs       # Welcome page handler
│   │   └── mod.rs           # Handler module exports
│   ├── middleware/          # HTTP middleware
│   │   ├── handle_inertia_requests.rs  # Inertia middleware
│   │   └── mod.rs           # Middleware exports + example_middleware
│   └── mod.rs               # HTTP module exports
├── lib.rs                   # Library root, re-exports all modules
├── listeners/               # Event listeners
│   └── mod.rs               # Auto-discovery note
├── main.rs                  # Entry point (sets mimalloc, runs app)
├── models/                  # Database models
│   ├── user.rs              # User model + factory + auth
│   └── mod.rs               # Model exports
├── routes/                  # Route definitions
│   ├── api.rs               # API routes (/api/version)
│   ├── channels.rs          # Broadcast channels
│   ├── mod.rs               # Routes module exports
│   └── web.rs               # Web routes (/)
├── routes.rs                # (Not present - routes are in routes/)
├── testing.rs               # Testing utilities
└── app.rs                   # (Duplicate? See root app.rs)
```

**Note**: There's both `src/app.rs` and `src/lib.rs` exporting `app::{configure, create}`. The actual bootstrap is in `src/app.rs`.

## Frontend Source (`resources/`)

```
resources/
├── css/
│   └── app.css              # Global styles + Tailwind imports
├── images/
│   ├── laravel.svg          # Laravel logo
│   └── sky.webp             # Background image for welcome page
├── js/
│   ├── app.tsx              # Main entry point (Inertia app setup)
│   ├── pages/               # Inertia page components
│   │   ├── Error.tsx        # Error page component
│   │   └── Welcome.tsx      # Welcome page with WebGPU terrain
│   └── welcome/             # Welcome page specific code
│       ├── terrain.ts       # WebGPU terrain rendering
│       └── terrain.wgsl     # WGSL shader for terrain
└── views/
    └── app.html             # HTML template (Inertia root view)
```

## Database (`database/`)

```
database/
├── migrations/              # Forward-only migrations
│   ├── 0001_01_01_000000_create_users_table.rs
│   ├── 0001_01_01_000001_create_cache_table.rs
│   └── 0001_01_01_000002_create_jobs_table.rs
├── schema/                  # Schema dumps (empty, only .gitkeep)
└── seeders/
    └── mod.rs               # Database seeder (currently minimal)
```

## Storage (`storage/`)

```
storage/
├── app/                     # Application storage
│   └── database.sqlite      # SQLite database (dev)
├── framework/               # Framework cache/sessions/views
│   ├── cache/               # File cache (if used)
│   ├── sessions/            # File sessions (if used)
│   └── views/               # Compiled views (if used)
└── logs/                    # Application logs
```

## Tests (`tests/`)

```
tests/
├── api.rs                   # API feature tests
└── welcome.rs               # Welcome page tests
```

## Public Assets (`public/`)

```
public/
├── favicon.ico
├── robots.txt
└── build/                   # Built frontend assets (after `npm run build`)
    ├── assets/
    │   ├── app-[hash].css
    │   └── app-[hash].js
    └── manifest.json        # Vite manifest for asset loading
```

## Configuration Files

| File | Purpose |
|------|---------|
| `Cargo.toml` | Rust dependencies, package metadata, profiles |
| `Cargo.lock` | Locked dependency versions |
| `rustfmt.toml` | Rust formatting rules |
| `package.json` | Node.js dependencies, scripts |
| `package-lock.json` | Locked Node.js dependencies |
| `tsconfig.json` | TypeScript configuration |
| `vite.config.ts` | Vite + Vite Plus configuration |
| `.env.example` | Environment variable template |
| `.gitignore` | Git ignore patterns |

## Directory Responsibilities

| Directory | Responsibility |
|-----------|----------------|
| `src/app.rs` | Application bootstrap: migrations, auth, routing, middleware |
| `src/config/` | Typed configuration structs with `#[config::section]` |
| `src/console/` | Artisan-style commands + scheduled tasks |
| `src/events/` | Event definitions (for broadcasting/queues) |
| `src/http/handlers/` | Request handling logic (thin controllers) |
| `src/http/middleware/` | Cross-cutting HTTP concerns |
| `src/listeners/` | Event listeners (auto-discovered via attribute) |
| `src/models/` | Database models, factories, policies |
| `src/routes/` | Route registration by domain (web, api, channels) |
| `src/testing/` | Test helpers, fakes, application factory |
| `database/migrations/` | Schema changes (forward-only, versioned) |
| `database/seeders/` | Test/development data seeding |
| `database/schema/` | Schema dump output (optional) |
| `resources/js/pages/` | Inertia page components (React + TypeScript) |
| `resources/css/` | Global styles, Tailwind imports |
| `resources/views/` | Root HTML template for Inertia |
| `public/` | Static assets + built frontend output |
| `storage/` | Runtime writable directories (logs, cache, SQLite) |
| `tests/` | Integration/feature tests using `#[laravel::test]` |

## Module Organization Conventions

1. **One model per file** — Model, factory, and policy in same file
2. **Handlers grouped by resource** — `handlers/admin/posts.rs`, `handlers/public/comments.rs`
3. **Routes split by middleware domain** — `web.rs` (session+CSRF), `api.rs` (stateless), `channels.rs` (broadcast)
4. **Config as structs** — Each section in its own file, composed in `config/mod.rs`
5. **Events/listeners co-located** — Small sets in single files, `#[listener]` auto-discovery
6. **Seeders in database/seeders/** — Composed in `database/seeders/mod.rs`

## Build Artifacts (Not in Git)

- `target/` — Cargo build output
- `node_modules/` — npm dependencies
- `public/build/` — Vite build output
- `storage/app/database.sqlite` — SQLite database file
- `storage/logs/*.log` — Log files