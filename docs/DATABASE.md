# Database Documentation

## Tables

### users

| Column | Type | Constraints | Notes |
|--------|------|-------------|-------|
| `id` | BIGINT / BIGSERIAL | PRIMARY KEY | Auto-increment |
| `name` | VARCHAR(255) | NOT NULL | |
| `email` | VARCHAR(255) | NOT NULL, UNIQUE | |
| `email_verified_at` | TIMESTAMP | NULLABLE | |
| `password` | VARCHAR(255) | NOT NULL | Bcrypt hash |
| `remember_token` | VARCHAR(100) | NULLABLE | 60-char token |
| `created_at` | TIMESTAMP | NOT NULL | Auto-managed |
| `updated_at` | TIMESTAMP | NOT NULL | Auto-managed |

**Indexes:**
- PRIMARY KEY on `id`
- UNIQUE on `email`

**Relationships:**
- Has many `sessions` (via `sessions.user_id`)

---

### sessions

| Column | Type | Constraints | Notes |
|--------|------|-------------|-------|
| `id` | VARCHAR(255) | PRIMARY KEY | Session ID (not auto-increment) |
| `user_id` | BIGINT | NULLABLE, INDEX, FK | References `users.id` |
| `ip_address` | VARCHAR(45) | NULLABLE | IPv4/IPv6 |
| `user_agent` | TEXT | NULLABLE | |
| `payload` | LONGTEXT | NOT NULL | Serialized session data |
| `last_activity` | TIMESTAMP | INDEX | Used for expiration |

**Indexes:**
- PRIMARY KEY on `id`
- INDEX on `user_id`
- INDEX on `last_activity`

**Foreign Keys:**
- `user_id` → `users.id` (NULLABLE, ON DELETE SET NULL implied)

---

### cache (from `laravel::cache::tables!()`)

| Column | Type | Constraints | Notes |
|--------|------|-------------|-------|
| `key` | VARCHAR(255) | PRIMARY KEY | Cache key |
| `value` | LONGTEXT / BLOB | NOT NULL | Serialized value |
| `expiration` | INTEGER / BIGINT | NOT NULL | Unix timestamp |

**Indexes:**
- PRIMARY KEY on `key`

---

### cache_locks (from `laravel::cache::tables!()`)

| Column | Type | Constraints | Notes |
|--------|------|-------------|-------|
| `key` | VARCHAR(255) | PRIMARY KEY | Lock key |
| `owner` | VARCHAR(255) | NOT NULL | Lock owner identifier |
| `expiration` | INTEGER / BIGINT | NOT NULL | Unix timestamp |

**Indexes:**
- PRIMARY KEY on `key`

---

### jobs (from `laravel::queue::tables!()`)

| Column | Type | Constraints | Notes |
|--------|------|-------------|-------|
| `id` | BIGSERIAL | PRIMARY KEY | Auto-increment |
| `queue` | VARCHAR(255) | NOT NULL, INDEX | Queue name |
| `payload` | LONGTEXT / BLOB | NOT NULL | Serialized job data |
| `attempts` | SMALLINT / INTEGER | NOT NULL | Attempt count |
| `reserved_at` | INTEGER / BIGINT | NULLABLE, INDEX | Reservation timestamp |
| `available_at` | INTEGER / BIGINT | NOT NULL, INDEX | Available timestamp |
| `created_at` | INTEGER / BIGINT | NOT NULL | Creation timestamp |

**Indexes:**
- PRIMARY KEY on `id`
- INDEX on `queue`
- INDEX on `reserved_at`
- INDEX on `available_at`

---

### failed_jobs (from `laravel::queue::tables!()`)

| Column | Type | Constraints | Notes |
|--------|------|-------------|-------|
| `id` | BIGSERIAL | PRIMARY KEY | Auto-increment |
| `uuid` | CHAR(36) | NOT NULL, UNIQUE | UUID v7 |
| `connection` | TEXT | NOT NULL | Queue connection name |
| `queue` | TEXT | NOT NULL | Queue name |
| `payload` | LONGTEXT / BLOB | NOT NULL | Serialized job data |
| `exception` | LONGTEXT / TEXT | NOT NULL | Exception message |
| `failed_at` | TIMESTAMP | NOT NULL, DEFAULT NOW() | Failure timestamp |

**Indexes:**
- PRIMARY KEY on `id`
- UNIQUE on `uuid`

---

## Conventions

### Soft Deletes
- **Not implemented** in current migrations
- No `deleted_at` column on any table
- If needed, would use `table.soft_deletes()` in migrations

### Timestamps
- **`created_at`** / **`updated_at`**: Added via `table.timestamps()` macro
- Type: `TIMESTAMP` (with timezone in PostgreSQL, without in SQLite)
- Auto-managed by model layer on create/update

### Remember Token
- Added via `table.remember_token()` macro
- Creates `remember_token VARCHAR(100) NULLABLE`
- Used for "remember me" functionality

### UUIDs
- **Users table**: Uses auto-increment `id` (BIGINT), not UUID
- **Failed jobs**: Uses `uuid` column (CHAR(36)) for unique identification
- Model layer supports `laravel::str::Uuid` for custom UUID fields

### Primary Keys
- All tables use `id` as primary key name
- Users: `BIGSERIAL` / `BIGINT` auto-increment
- Sessions: `VARCHAR(255)` (session ID string)
- Cache: `VARCHAR(255)` (cache key)
- Jobs: `BIGSERIAL` auto-increment

### Foreign Keys
- Defined implicitly via column naming (`user_id` → `users.id`)
- No explicit FK constraints in migration macros (SQLite doesn't enforce by default)
- Application-level enforcement via model relationships

### Indexes
- Created via `.index()` on column definition
- `email` unique index on users
- `user_id` index on sessions
- `last_activity` index on sessions (for cleanup)
- `queue`, `reserved_at`, `available_at` indexes on jobs

## Model Definitions

### User (src/models/user.rs)

```rust
#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: u64,
    pub name: String,
    pub email: String,
    pub email_verified_at: Option<Timestamp>,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
```

**Relationships defined in model layer:**
- Has many sessions (via `user_id` on sessions table)
- Factory: `UserFactory` with `definition()` and `unverified()` state

### ExampleEvent (src/events/mod.rs)

```rust
#[derive(Event)]
pub struct ExampleEvent {
    pub id: u64,
}
```
- Not persisted to database (event broadcasting only)

## Migration Files

| File | Description |
|------|-------------|
| `0001_01_01_000000_create_users_table.rs` | Users + sessions tables |
| `0001_01_01_000001_create_cache_table.rs` | Cache + cache_locks tables |
| `0001_01_01_000002_create_jobs_table.rs` | Jobs + failed_jobs tables |

## Schema Directory

- `database/schema/` — Currently empty (only `.gitkeep`)
- Intended for schema dump files if using `laravel schema:dump`

## Configuration References

| Setting | Default | Tables Affected |
|---------|---------|-----------------|
| `SESSION_DRIVER=database` | database | `sessions` |
| `SESSION_TABLE=sessions` | sessions | `sessions` |
| `CACHE_STORE=database` | database | `cache`, `cache_locks` |
| `DB_CACHE_TABLE=cache` | cache | `cache` |
| `DB_CACHE_LOCK_TABLE=cache_locks` | cache_locks | `cache_locks` |
| `QUEUE_CONNECTION=database` | database | `jobs`, `failed_jobs` |
| `DB_QUEUE_TABLE=jobs` | jobs | `jobs` |
| `DB_QUEUE_FAILED_TABLE=failed_jobs` | failed_jobs | `failed_jobs` |

## Unknown / Not Implemented

- [ ] Password reset tokens table
- [ ] Email verification tokens table
- [ ] Personal access tokens table (Sanctum-style)
- [ ] OAuth clients/tokens tables
- [ ] Soft deletes on any table
- [ ] Custom pivot tables for many-to-many relationships
- [ ] Full-text search indexes
- [ ] Partitioned tables