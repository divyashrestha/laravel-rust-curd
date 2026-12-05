# Coding Rules & Conventions

Inferred from the actual codebase — **do not invent rules not present in the code**.

---

## Naming Conventions

| Element | Convention | Example |
|---------|------------|---------|
| **Rust files** | snake_case | `handle_inertia_requests.rs`, `user.rs` |
| **Rust modules** | snake_case | `src/http/handlers/mod.rs` |
| **Structs/Enums** | PascalCase | `User`, `UserFactory`, `ExampleEvent` |
| **Functions/Methods** | snake_case | `show`, `index`, `definition` |
| **Constants** | SCREAMING_SNAKE_CASE | `POSTS_LIST_PREFIX` (inferred from docs) |
| **Type parameters** | PascalCase | `T`, `User` |
| **Database tables** | snake_case, plural | `users`, `sessions`, `cache_locks` |
| **Database columns** | snake_case | `email_verified_at`, `remember_token` |
| **Environment variables** | SCREAMING_SNAKE_CASE | `DATABASE_URL`, `SESSION_DRIVER` |
| **React components** | PascalCase | `Welcome.tsx`, `Error.tsx` |
| **React props interfaces** | `Props` suffix | `interface Props { ... }` |
| **CSS classes** | kebab-case (Tailwind) | `min-h-screen`, `text-[#706f6c]` |

---

## Folder/File Patterns

### Backend (Rust)

```
src/
├── app.rs                    # Application bootstrap (single entry)
├── config/                   # One file per config section
│   ├── database.rs           # Database connections
│   ├── services.rs           # External services (Sentry)
│   └── cors.rs               # CORS (referenced in mod.rs)
├── console/                  # Commands + schedule
│   ├── inspire.rs            # One command per file
│   └── mod.rs                # #[schedule::tasks] macro
├── events/                   # Event definitions
│   └── mod.rs                # Small events co-located
├── http/
│   ├── handlers/             # One file per resource/domain
│   │   ├── welcome.rs        # Page handlers
│   │   └── mod.rs            # Re-exports
│   ├── middleware/           # One file per middleware
│   │   ├── handle_inertia_requests.rs
│   │   └── mod.rs            # Re-exports + inline middleware
│   └── mod.rs
├── listeners/                # Auto-discovered via #[listener]
│   └── mod.rs                # Just a note
├── main.rs                   # Entry point (global allocator + run)
├── models/                   # One file per model
│   ├── user.rs               # Model + Factory + Policy
│   └── mod.rs                # Re-exports
├── routes/                   # One file per route group
│   ├── web.rs                # Session + CSRF + Inertia
│   ├── api.rs                # Stateless JSON
│   ├── channels.rs           # Broadcast
│   └── mod.rs
├── testing.rs                # Test utilities
└── lib.rs                    # Re-exports all modules
```

**Key Patterns:**
- **One model per file** — Model, Factory, and Policy in same file (`user.rs`)
- **Handlers grouped by resource/domain** — Not one file per action
- **Routes split by middleware domain** — `web`, `api`, `channels`
- **Config as structs** — `#[config::section]` functions in `config/*.rs`
- **Commands in `console/`** — One file per command, schedule in `mod.rs`
- **Events/Listeners co-located** — Small sets in single files

### Frontend (React + TypeScript)

```
resources/
├── js/
│   ├── app.tsx               # Inertia app entry point
│   ├── pages/                # One file per Inertia page
│   │   ├── Welcome.tsx       # Page component
│   │   └── Error.tsx         # Error page
│   └── welcome/              # Page-specific code
│       ├── terrain.ts        # Logic
│       └── terrain.wgsl      # Shaders
├── css/
│   └── app.css               # Global + Tailwind imports
└── views/
    └── app.html              # Root HTML template
```

**Key Patterns:**
- **Pages in `resources/js/pages/`** — Match route names (Welcome → Welcome.tsx)
- **Page-specific code in subfolder** — `welcome/` for Welcome page
- **Props interface named `Props`** — Standard in components
- **Default export for page components** — `export default function Welcome()`

---

## Typing Rules

### Rust

1. **Explicit types for public APIs** — Function signatures use explicit types
2. **Type inference for locals** — `let x = ...` preferred inside functions
3. **`#[model]` attribute on models** — Enables ORM features
4. **`#[derive(Authenticatable)]` on User** — For session auth
5. **`#[factory(Model)]` on factory structs** — Enables factory pattern
6. **`#[laravel::input]` + `#[validate(...)]` on input structs** — For validation (available, not used yet)
7. **`#[laravel::query]` on query structs** — For query params (available, not used yet)
8. **`#[middleware]` on middleware functions** — For inline middleware
9. **`#[command("name")]` on console commands** — For Artisan-style commands
10. **`#[schedule::tasks]` on schedule function** — For scheduled tasks

### TypeScript

1. **Strict mode** — `tsconfig.json` has `"strict": true` (inferred)
2. **Props interface** — `interface Props { ... }` for component props
3. **Inline types for simple objects** — `{ key: string }` for simple cases
4. **Path aliases** — `@/` for `resources/js/` (inferred from Vite config)

---

## Architectural Patterns

### Thin Controllers (Handlers)

Handlers in `src/http/handlers/` are **thin**:
- Extract params/query/body
- Call authorization (policies)
- Delegate to model layer
- Return response

```rust
// src/http/handlers/welcome.rs
pub async fn show() -> Page {
    inertia::render("Welcome", props! { laravelVersion => laravel::VERSION })
}
```

### Model-Centric Logic

Business logic lives in **models** (`src/models/`):
- Relationships defined via attributes (`#[belongs_to]`, `#[has_many]`, etc.)
- Factories inline with model
- Policies inline with model (when implemented)

```rust
// src/models/user.rs
#[model]
#[derive(Authenticatable)]
pub struct User { ... }

#[factory(User)]
pub struct UserFactory;
```

### Service Layer

**No separate service layer yet.** The codebase uses:
- Direct model calls from handlers
- `laravel::model::create!` macro for inserts
- Query builder on models

If services are added, they would go in `src/services/` (not currently present).

### Form Requests / Validation

**Validation infrastructure exists but not used:**
- `#[laravel::input]` attribute on input structs
- `#[validate(...)]` attributes on fields
- `Valid<T>` extractor in handler signatures
- `Query<T>` extractor for query params

### Middleware

Two types:
1. **Struct middleware** — `HandleInertiaRequests` implements `inertia::Middleware`
2. **Function middleware** — `#[middleware]` attribute on async functions

Applied in `src/app.rs` via `.with_middleware()`.

### Events & Listeners

- Events: `#[derive(Event)]` on structs in `src/events/`
- Listeners: Auto-discovered via `#[listener]` attribute (see `src/listeners/mod.rs`)
- Broadcasting: Defined in `src/routes/channels.rs`

### Configuration

- Struct-based with `#[config::section]` attribute
- Environment-driven via `Env` parameter
- Composed in `config/mod.rs`

---

## Linter Configurations

### Rust (rustfmt.toml)

```toml
max_width = 120
```

**CI Checks:**
- `cargo fmt --check` — Formatting
- `cargo clippy --all-targets -- -D warnings` — Linting (deny warnings)

### Frontend (package.json scripts)

```json
{
  "types:check": "tsc --noEmit",
  "check": "vp check",
  "check:fix": "vp check --fix"
}
```

- **TypeScript**: `tsc --noEmit` for type checking
- **Lint/Format**: `vp check` (Vite Plus / VoidZero tooling)

---

## Git Conventions

From recent history:
- **Commit format**: `type: description` (e.g., `docs: add architecture...`)
- **Co-authored-by**: `Co-Authored-By: Claude Opus 4.5 <noreply@anthropic.com>`
- **Branch naming**: `docs/architecture-database-docs`, `features/blog-mvp`

---

## Testing Patterns

### Test File Location

- `tests/` — Integration/feature tests
- `#[laravel::test]` attribute on test functions
- Test functions named descriptively: `the_welcome_page_renders`, `the_api_reports_laravels_version`

### Test Helpers

- `app.get()`, `app.post()` — HTTP test client
- `.await.assert_ok()` — Assert 2xx
- `.assert_json(json!(...))` — Assert JSON response

### Test Utilities

- `laravel::testing::prelude::*` — Test imports
- Subsystem fakes available: `queue::fake`, `mail::fake`, etc. (framework features)

---

## File References for Patterns

| Pattern | Reference File |
|---------|----------------|
| App bootstrap | `src/app.rs` |
| Model + Factory + Policy | `src/models/user.rs` |
| Handler (page) | `src/http/handlers/welcome.rs` |
| Middleware (struct) | `src/http/middleware/handle_inertia_requests.rs` |
| Middleware (function) | `src/http/middleware/mod.rs` |
| Route group (web) | `src/routes/web.rs` |
| Route group (api) | `src/routes/api.rs` |
| Broadcast channels | `src/routes/channels.rs` |
| Console command | `src/console/inspire.rs` |
| Schedule | `src/console/mod.rs` |
| Event definition | `src/events/mod.rs` |
| Listener note | `src/listeners/mod.rs` |
| Config section | `src/config/database.rs` |
| Frontend page | `resources/js/pages/Welcome.tsx` |
| Frontend error | `resources/js/pages/Error.tsx` |
| Test (web) | `tests/welcome.rs` |
| Test (api) | `tests/api.rs` |
| Rust formatting | `rustfmt.toml` |
| CI pipeline | `.github/workflows/ci.yml` |