# AI Agent Rulebook — laravel-rust-curd

> **Purpose**: This file tells AI agents how to work in this repository. Read it first, follow it strictly.

---

## 📁 Repository Overview

| Aspect | Detail |
|--------|--------|
| **Stack** | Rust 1.99 + Laravel for Rust 0.1.x (Axum) + React 19 + Inertia.js v3 + TailwindCSS 4 + SQLite/PostgreSQL |
| **Architecture** | Monolithic full-stack, Inertia SSR-optional, session auth |
| **Key Dir** | `src/` (Rust), `resources/js/` (React), `database/` (migrations), `tests/` |
| **Config** | `.env.example` → `.env` (not committed), `Cargo.toml`, `package.json` |

---

## 🚫 Strict Rules

### 1. **NEVER edit files outside the task scope**
- If asked to fix a bug in `src/http/handlers/`, do NOT touch `resources/js/`, `database/`, `docs/`, etc.
- If asked to write docs in `docs/`, do NOT modify `src/`, `tests/`, etc.
- Each task has a bounded context — stay in it.

### 2. **NEVER invent code, endpoints, or patterns not in the codebase**
- Check existing files first (`src/`, `tests/`, `docs/`)
- If a pattern doesn't exist, say "NOT IMPLEMENTED" — don't create it unless asked
- Example: No login route exists → don't add one unless explicitly asked

### 3. **ALWAYS read relevant docs/ files before starting work**
- Use the **Context Routing Table** below to know which docs to read
- If docs are missing/outdated, update them as part of the task

### 4. **Follow existing patterns exactly**
- See `docs/CODING_RULES.md` for naming, structure, typing patterns
- Match sibling files — if `welcome.rs` exists, follow its style

### 5. **Run lint/test before claiming done**
- Rust: `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test`
- Frontend: `npm run types:check && npm run check && npm run build`
- CI must pass (see `.github/workflows/ci.yml`)

---

## 📚 Context Routing Table — Which Docs to Read

| Task Type | Required Reading (in order) |
|-----------|----------------------------|
| **Add/modify API endpoint** | `docs/API.md` → `docs/CODING_RULES.md` (handlers section) → `src/routes/api.rs` |
| **Add/modify web page (Inertia)** | `docs/API.md` (web routes) → `docs/CODING_RULES.md` (frontend section) → `resources/js/pages/` |
| **Add/modify database schema** | `docs/DATABASE.md` → `docs/CODING_RULES.md` (models section) → `database/migrations/` |
| **Add/modify auth/authorization** | `docs/SECURITY.md` → `docs/CODING_RULES.md` (policies) → `src/models/user.rs`, `src/app.rs` |
| **Add/modify validation** | `docs/API.md` (validation) → `docs/SECURITY.md` (input validation) → `src/http/handlers/` |
| **Add/modify queue/job/event** | `docs/ARCHITECTURE.md` (queue layer) → `src/console/`, `src/events/`, `src/listeners/` |
| **Add/modify frontend component** | `docs/CODING_RULES.md` (frontend) → `resources/js/pages/`, `resources/js/app.tsx` |
| **Write/modify tests** | `docs/TESTING.md` → `tests/api.rs`, `tests/welcome.rs` |
| **Update documentation** | `docs/CHANGELOG.md` → relevant doc file |
| **Refactor/cleanup** | `docs/CODING_RULES.md` → `docs/ARCHITECTURE.md` → affected source files |
| **Security review** | `docs/SECURITY.md` → `docs/ARCHITECTURE.md` (auth flow) → relevant source |
| **Debug CI failure** | `.github/workflows/ci.yml` → `docs/TESTING.md` → run commands locally |

**Minimum**: Always read `docs/ARCHITECTURE.md` + `docs/CODING_RULES.md` for any code task.

---

## 🛠️ Standard Commands

### Development
```bash
# Start all dev servers (Rust + Queue + Vite)
npm run dev

# Rust server only (with auto-reload)
npm run dev:server

# Queue worker only
npm run dev:queue

# Vite frontend only
npm run dev:vite
```

### Lint & Format
```bash
# Rust
cargo fmt --check          # Check format
cargo fmt                  # Auto-format
cargo clippy --all-targets -- -D warnings  # Lint (deny warnings)

# Frontend
npm run types:check        # TypeScript check
npm run check              # Lint + format check
npm run check:fix          # Auto-fix
```

### Test
```bash
# All Rust tests
cargo test

# Specific test file
cargo test --test api
cargo test --test welcome

# Filter by name
cargo test welcome

# Frontend build (includes typecheck)
npm run build
```

### Database
```bash
# Run migrations (via laravel CLI or cargo)
laravel migrate
# or
cargo run -- migrate

# Fresh migrate + seed
laravel migrate:fresh --seed
```

### Build
```bash
# Production frontend build
npm run build

# SSR build
npm run build:ssr
```

---

## 📂 Key File Patterns (Reference)

| Need | Look At |
|------|---------|
| App bootstrap | `src/app.rs` |
| Route registration | `src/routes/web.rs`, `api.rs`, `channels.rs` |
| Handler (controller) | `src/http/handlers/*.rs` |
| Middleware | `src/http/middleware/*.rs` |
| Model + Factory + Policy | `src/models/user.rs` |
| Config section | `src/config/*.rs` |
| Migration | `database/migrations/*.rs` |
| Console command | `src/console/*.rs` |
| Schedule | `src/console/mod.rs` |
| Event | `src/events/mod.rs` |
| Inertia page | `resources/js/pages/*.tsx` |
| React entry | `resources/js/app.tsx` |
| Test | `tests/*.rs` |
| CI config | `.github/workflows/ci.yml` |

---

## 🏗️ Architectural Patterns (Enforced)

### Handlers = Thin Controllers
```rust
// GOOD: Delegate to model, return response
pub async fn show(Params(id): Params<u64>) -> Result<Json<Value>> {
    let user = User::find(id).await?.ok_or_else(|| abort(404))?;
    Ok(Json(json!({ "data": user })))
}
```

### Models = Business Logic
- Relationships via attributes: `#[belongs_to]`, `#[has_many]`, `#[belongs_to_many]`
- Factory inline: `#[factory(User)] pub struct UserFactory;`
- Policy inline (when implemented): `#[laravel::auth::policy] impl UserPolicy { ... }`

### No Service Layer (Yet)
- Direct model calls from handlers
- If needed later → `src/services/` (doesn't exist currently)

### Validation = Form Requests (When Used)
```rust
#[laravel::input]
#[validate(authenticated)]
pub struct StorePost {
    #[validate(required, max_length(255))]
    pub title: String,
}

pub async fn store(Valid(input): Valid<StorePost>) -> Result { ... }
```

### Routes Split by Middleware Domain
- `web.rs` — Session + CSRF + Inertia
- `api.rs` — Stateless JSON
- `channels.rs` — Broadcast auth

---

## 🔐 Security Baseline (Must Maintain)

| Requirement | Current Status |
|-------------|----------------|
| Session auth on web routes | ✅ Via `auth.session::<model::Users<User>>()` |
| CSRF on state-changing web routes | ✅ `PreventRequestForgery` on `web` group |
| Password hashing | ✅ `PasswordHash` (bcrypt, 12 rounds) |
| SQL injection prevention | ✅ Parameterized queries (SQLx) |
| Secrets in `.env` (not git) | ✅ `.gitignore` includes `.env` |
| Rate limiting | ❌ NOT IMPLEMENTED — add if needed |
| Auth UI (login/register) | ❌ NOT IMPLEMENTED — stub only |
| Policies (RBAC) | 🟡 STUBS — referenced, not implemented |

---

## 📝 Documentation Maintenance

When you change code, **update the corresponding doc**:

| Code Change | Update Doc |
|-------------|------------|
| New route/endpoint | `docs/API.md` |
| New table/column | `docs/DATABASE.md` |
| New folder/file pattern | `docs/PROJECT_STRUCTURE.md` |
| New feature/role | `docs/PRD.md` |
| New naming convention | `docs/CODING_RULES.md` |
| Auth/policy/validation change | `docs/SECURITY.md` |
| Test command/coverage change | `docs/TESTING.md` |
| Any user-facing change | `docs/CHANGELOG.md` (Unreleased section) |

**Format**: Follow existing Markdown tables and `[x]`/`[ ]` checkboxes in PRD.

---

## 🤝 Commit Format

```
<type>: <description>

[optional body explaining why]

Co-Authored-By: Claude Opus 4.5 <noreply@anthropic.com>
```

**Types**: `feat`, `fix`, `docs`, `refactor`, `test`, `chore`, `ci`, `build`, `security`

**Examples**:
- `feat: add user registration endpoint`
- `fix: handle SQLite migration edge case`
- `docs: update API.md with new admin routes`
- `security: add rate limiting to API routes`

---

## 🚨 Common Pitfalls to Avoid

| Pitfall | Prevention |
|---------|------------|
| Adding `role` column without migration | Create migration in `database/migrations/` |
| Forgetting CSRF on new web POST route | Add to `web` middleware group in `app.rs` |
| Using raw SQL instead of query builder | Use `Model::query()` or `table.*` macros |
| Adding frontend route without Inertia page | Create `resources/js/pages/PageName.tsx` |
| Skipping `cargo fmt` before commit | Run `cargo fmt` locally, CI will catch it |
| Adding dependency without updating lockfiles | `cargo update` / `npm install` commits both |
| Writing tests without `#[laravel::test]` | Use the attribute, inject `app: Application` |

---

## 📌 Quick Reference: What Exists vs. What Doesn't

| Feature | Exists? | Location / Notes |
|---------|---------|------------------|
| User model | ✅ | `src/models/user.rs` |
| Login page | ❌ | Not implemented |
| Register page | ❌ | Not implemented |
| Password reset | ❌ | Not implemented |
| Email verification | ❌ | Column only |
| Admin policies | 🟡 | Referenced in handlers, not defined |
| Role column | ❌ | Not on users table |
| API resources | ❌ | Only `/api/version` |
| Validation | 🟡 | Infrastructure only |
| Queue jobs | ✅ | Infrastructure, no custom jobs |
| Scheduled tasks | ✅ | `inspire` hourly |
| Broadcast | ✅ | `example-channel` only |
| File upload | ❌ | Config only |
| Sentry | 🟡 | Config only (`SENTRY_DSN`) |
| Tests | 🟡 | 2 feature tests only |

---

## 🎯 Agent-Specific Notes

### If you are a **code agent**:
- Read `docs/CODING_RULES.md` first
- Match existing patterns exactly
- Run full lint/test suite before done

### If you are a **docs agent**:
- Read all `docs/*.md` first
- Update `CHANGELOG.md` Unreleased section
- Keep tables/checkboxes consistent

### If you are a **security agent**:
- Read `docs/SECURITY.md` + `docs/ARCHITECTURE.md`
- Check auth flow in `src/app.rs` + `src/models/user.rs`
- Verify policies in handlers vs. definitions

### If you are a **test agent**:
- Read `docs/TESTING.md`
- Use `#[laravel::test]` + `app: Application`
- Follow `tests/api.rs` and `tests/welcome.rs` patterns

---

## 🔗 Related Files (Always Current)

- `CLAUDE.md` — Minimal, may have session-specific notes
- `README.md` — User-facing setup guide
- `.env.example` — All configurable options
- `AGENTS.md` — This file (source of truth for agents)

---

*Last updated: 2026-12-05 (with documentation suite commit `2652f05`)*
*Keep this file in sync with `docs/` changes.*