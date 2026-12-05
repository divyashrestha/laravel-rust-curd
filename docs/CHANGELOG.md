# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

---

## [Unreleased] - Current Development

### Added
- **Documentation suite** (commit `2652f05`)
  - `docs/ARCHITECTURE.md` — Tech stack, data flow, external integrations
  - `docs/DATABASE.md` — Schema, tables, columns, indexes, conventions
  - `docs/PROJECT_STRUCTURE.md` — Directory tree with responsibilities
  - `docs/PRD.md` — Reverse-engineered requirements, roles, features [x]/[ ]
  - `docs/API.md` — Routes, endpoints, auth, validation, responses
  - `docs/CODING_RULES.md` — Naming, patterns, typing, architecture from code
  - `docs/SECURITY.md` — Auth, RBAC, validation, CSRF, secrets, gaps
  - `docs/TESTING.md` — Commands, coverage, CI, gaps
  - `docs/CHANGELOG.md` — This file

### Changed
- **Branch**: Created `docs/architecture-database-docs` for documentation work

---

## [0.1.0] - 2026-12-04

### Added - Initial Release (commit `87dec94`)

#### Core Framework
- Laravel for Rust application structure
- Axum-based HTTP server with Inertia.js v3
- Rust 1.99 (Edition 2024) with mimalloc allocator

#### Database
- SQLite for local development (`sqlite://storage/app/database.sqlite`)
- PostgreSQL support for production
- Forward-only migrations:
  - `0001_01_01_000000_create_users_table.rs` — Users + Sessions tables
  - `0001_01_01_000001_create_cache_table.rs` — Cache + Cache Locks tables
  - `0001_01_01_000002_create_jobs_table.rs` — Jobs + Failed Jobs tables
- Schema builder macros (`table.id()`, `table.string()`, `table.timestamps()`, etc.)

#### Authentication
- Session-based authentication via `model::Users<User>`
- User model with `Authenticatable` derive
- Password hashing with `PasswordHash` (bcrypt)
- Remember token support
- Email verification column (no flow yet)

#### Frontend
- React 19 + TypeScript + TailwindCSS 4
- Inertia.js v3 for SPA experience
- Vite Plus (vp) for build tooling
- Welcome page with WebGPU terrain animation
- Error page component
- Inertia shared props (`name`, `status`)

#### Routing
- Web routes (`/` — welcome page)
- API routes (`/api/version` — version endpoint)
- Broadcast channels (`example-channel` — private)
- Health check (`/up`)

#### Middleware
- CSRF protection (`PreventRequestForgery`) on web routes
- Inertia middleware (`HandleInertiaRequests`) for shared props
- Example middleware placeholder

#### Console & Scheduling
- `inspire` command (hourly via scheduler)
- Schedule definition with `#[schedule::tasks]`

#### Events & Broadcasting
- `ExampleEvent` event definition
- Private broadcast channel (always allows)
- Listener auto-discovery via `#[listener]` attribute

#### Queue & Cache
- Database-backed queue (`jobs` table)
- Failed jobs table (`failed_jobs`)
- Database-backed cache (`cache` + `cache_locks` tables)
- Redis/SQS configuration available

#### Configuration
- Struct-based config with `#[config::section]`
- Environment-driven (`.env.example` with all options)
- CORS, Database, Services (Sentry) config modules

#### Testing
- Feature tests with `#[laravel::test]` attribute
- HTTP test client (`app.get()`, `app.post()`, etc.)
- Assertions (`assert_ok()`, `assert_json()`)
- Two tests: welcome page + API version

#### CI/CD
- GitHub Actions workflow (`.github/workflows/ci.yml`)
- Rust: fmt, clippy, test (with PostgreSQL 18 service)
- Frontend: typecheck, lint, build (Node 24)
- Concurrency control on PRs

#### Development Tooling
- `npm run dev` — Concurrent server, queue, Vite
- `nodemon` for auto-reload on Rust/frontend changes
- `cargo fmt` / `cargo clippy` for Rust linting
- `vp check` / `vp check --fix` for frontend linting
- `tsc --noEmit` for TypeScript checking

---

## [0.0.0] - 2026-12-04 (Pre-release)

### Added - Initial Commit (commit `87dec94`)
- Project scaffold with all base files
- Cargo.toml with `laravel-rust` dependency
- package.json with React/Inertia/Vite dependencies
- Basic directory structure
- README.md with setup instructions
- AGENTS.md with project conventions
- CLAUDE.md (minimal)
- LICENSE.md (MIT)
- .gitignore, .gitattributes
- rustfmt.toml (max_width = 120)
- tsconfig.json, vite.config.ts
- build.rs (empty)

### Changed - Switch to SQLite (commit `a63c159`)
- Changed default database from PostgreSQL to SQLite for local development
- Updated `.env.example` and `config/database.rs`
- Added SQLite file creation in `app.rs` boot hook

---

## Milestone Summary

### Current Staging Milestone: "Foundation + Documentation"

| Area | Status |
|------|--------|
| **Core Framework** | ✅ Complete |
| **Database Layer** | ✅ Complete (migrations, models, schema) |
| **Authentication Backend** | ✅ Complete (model, sessions, hashing) |
| **Authentication UI/Flows** | ❌ Missing (login, register, logout, reset) |
| **Authorization (Policies)** | 🟡 Stubs only (referenced, not implemented) |
| **Frontend Pages** | 🟡 Minimal (Welcome, Error only) |
| **API Endpoints** | 🟡 Minimal (/api/version only) |
| **Admin Panel** | ❌ Missing |
| **Queue/Jobs** | ✅ Infrastructure ready |
| **Cache** | ✅ Infrastructure ready |
| **Broadcasting** | ✅ Infrastructure ready |
| **Testing** | 🟡 Minimal (2 feature tests) |
| **CI/CD** | ✅ Complete |
| **Documentation** | ✅ Complete (8 docs files) |

### Next Milestone Candidates

1. **Auth Flows** — Login, register, logout, password reset, email verification
2. **Admin Panel** — User management, role assignment, policy implementation
3. **REST API** — Resource routes with validation, pagination, filtering
4. **Frontend Features** — Dashboard, forms, tables, components
5. **Test Coverage** — Expand to cover auth, policies, CRUD, queue, events

---

## Version History

| Version | Date | Commits | Description |
|---------|------|---------|-------------|
| 0.1.0 | 2026-12-04 | 2 (`87dec94`, `a63c159`) | Initial release with SQLite switch |
| Unreleased | 2026-12-05 | 1 (`2652f05`) | Full documentation suite |

---

## Commit Format

```
<type>: <description>

[optional body]

Co-Authored-By: Claude Opus 4.5 <noreply@anthropic.com>
```

**Types:** `feat`, `fix`, `docs`, `refactor`, `test`, `chore`, `ci`, `build`

**Examples:**
- `feat: add user registration flow`
- `fix: handle SQLite migration edge case`
- `docs: update API.md with new endpoints`
- `refactor: extract service layer from handlers`