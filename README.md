<p align="center">
  <img src="https://raw.githubusercontent.com/Fakhir-Israr-200219/zyvor/main/logo.png" alt="Zyvor" width="180">
</p>

<h1 align="center">Zyvor</h1>

<p align="center"><strong>Schema-driven ORM for Rust — define once, generate everything.</strong></p>

<p align="center">
  <a href="https://crates.io/crates/zyvor"><img src="https://img.shields.io/crates/v/zyvor.svg" alt="crates.io"></a>
  <a href="https://crates.io/crates/zyvor"><img src="https://img.shields.io/crates/d/zyvor.svg" alt="downloads"></a>
  <a href="https://fakhir-israr-200219.github.io/zyvor-doc/"><img src="https://img.shields.io/badge/docs-book-blue" alt="docs"></a>
  <a href="#license"><img src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue" alt="license"></a>
</p>

<p align="center">
  📖 <a href="https://fakhir-israr-200219.github.io/zyvor-doc/"><strong>Documentation</strong></a> ·
  🚀 <a href="https://github.com/Fakhir-Israr-200219/zyvor-axum-demo">Axum example</a> ·
  🛠️ <a href="https://github.com/Fakhir-Israr-200219/zyvor-cli">CLI</a> ·
  📦 <a href="https://crates.io/crates/zyvor">crates.io</a>
</p>

---

Zyvor brings a Prisma-style workflow to Rust: write a `.zyvor` schema file, and the
CLI generates readable Rust — models, entities, typed fields, relations, and CRUD
input types. **No ORM macros to write, no hidden magic.**

> ⚡ **Status: v0.1 — active development.** Query builder, all four relation types,
> CRUD + bulk operations, transactions, nested eager loading, migration generation
> with diffing and tracking, and Axum integration are functional and tested against
> PostgreSQL. Read [Known limitations](#known-limitations) before adopting.

---

## How it works

```text
.zyvor/schema.zyvor  →  zyvor CLI  →  generated Rust  →  your app  →  PostgreSQL
```

```zyvor
model User {
    id    Int    @id @default(autoincrement())
    name  String
    email String @unique
    posts Post[]
}
```

```rust
let users = User::find()
    .with(User::posts)
    .where_(User::name.eq("Ali Khan"))
    .all(&pool)
    .await?;
```

One query for users, one for their posts. No N+1.

---

## Where Zyvor fits

Rust already has excellent database tooling. Zyvor's difference is **where the
schema lives**: a standalone `.zyvor` file that is the source of truth, rather
than macros in your code or an introspected live database.

| Crate | Schema comes from | Entity codegen | Eager loading | Macros you write |
|---|---|---|---|---|
| **Diesel** | live database (`diesel print-schema`) | ✅ | manual joins | `table!` + derives |
| **SeaORM** | live database (`sea-orm-cli generate entity`) | ✅ | ✅ `find_with_related` | derives |
| **SQLx** | your own SQL | ❌ | manual | `query!` (optional) |
| **Zyvor** | `.zyvor` schema file | ✅ | ✅ `.with` / `.with_nested` | none |

Zyvor is **v0.1 and less mature** than Diesel or SeaORM — narrower feature set,
PostgreSQL only, documented gaps. If you need production breadth today, use
Diesel or SeaORM. If you want a file-first workflow without writing macros,
that's the niche Zyvor is exploring.

---

## Quick Start

```bash
# 1. Install the CLI
cargo install zyvor-cli

# 2. Add the runtime (see the sqlx version rule below!)
cargo add zyvor
cargo add sqlx --features runtime-tokio,postgres,chrono
cargo add tokio --features full

# 3. Scaffold
zyvor init

# 4. Edit .zyvor/schema.zyvor and .zyvor/.env, then generate
zyvor dev

# 5. In a second terminal — creates the database if missing
zyvor migrate --apply
```

### ⚠️ The one rule that will save you an hour

**Your `sqlx` version must match Zyvor's.** Zyvor 0.1 uses `sqlx 0.8`.

```toml
sqlx = { version = "0.8", features = ["runtime-tokio", "postgres"] }
```

`cargo add sqlx` grabs the newest release. If you land on a different
major-minor, you'll get errors like:

```text
the trait bound `UserModel: FromRow<'r, PgRow>` is not satisfied
there are multiple different versions of crate `sqlx_core` in the dependency graph
```

That's not a Zyvor bug — two sqlx versions means two distinct `FromRow` traits.
Pin to `0.8` and it disappears. Verify with `cargo tree -i sqlx`.

### Order matters

`zyvor dev` **generates** the migration files. Running `migrate --apply` first
gives you `No migration files found`. Leave `dev` running in one terminal.

### Project structure

```text
my-api/
├── Cargo.toml
├── src/main.rs
└── .zyvor/
    ├── schema.zyvor          ← you edit this
    ├── .env                  ← DATABASE_URL (gitignored)
    ├── config.toml
    ├── generated/            ← CLI writes this, never edit by hand
    │   ├── mod.rs            ← flat re-exports
    │   ├── user/
    │   │   ├── mod.rs        ← Entity + Model + fields + relations
    │   │   └── types.rs      ← Create + Update structs
    │   └── post/
    │       ├── mod.rs
    │       └── types.rs
    └── migrations/
        ├── 0001_initial.sql
        ├── 0002_schema_update.sql
        └── snapshot.json
```

📖 Full walkthrough: [Quick Start guide](https://fakhir-israr-200219.github.io/zyvor-doc/getting-started/quick-start.html)

---

## Schema language

```zyvor
model User {
    id        Int       @id @default(autoincrement())
    name      String
    email     String    @unique
    age       Int
    bio       String?   @map("user_bio")
    createdAt DateTime  @default(now()) @map("created_at")

    profile   UserProfile?
    posts     Post[]
}

model Post {
    id        Int       @id @default(autoincrement())
    title     String
    content   String?
    published Boolean   @default(false)
    userId    Int       @map("user_id")

    user      User      @relation(fields: [userId], references: [id], onDelete: Cascade)
    comments  Comment[]
    tags      Tag[]     @relation(through: "post_tags", pivotFrom: "post_id", pivotTo: "tag_id")
}

model Tag {
    id    Int     @id @default(autoincrement())
    name  String  @unique
    posts Post[]  @relation(through: "post_tags", pivotFrom: "tag_id", pivotTo: "post_id")
}
```

| Category | Supported |
|---|---|
| Scalars | `Int` `String` `Boolean` `Float` `DateTime` `Decimal` `Json` |
| Modifiers | nullable `T?` |
| Field attrs | `@id` `@unique` `@default(...)` `@map("col")` `@relation(...)` |
| Model attrs | `@@map("table")` `@@unique([a, b])` `@@index([a, b])` |
| Relations | 1:N, N:1, 1:1, M:M (explicit pivot model) |
| Referential actions | `Cascade` `Restrict` `SetNull` `NoAction` |

Naming is automatic: `UserProfile` → `user_profiles`, `createdAt` → `created_at`.
`@map` / `@@map` override it. The same naming module feeds both the entity and
migration generators, so Rust and SQL can't drift apart.

📖 [Schema reference](https://fakhir-israr-200219.github.io/zyvor-doc/schema/models.html)

---

## Generated code

Plain, inspectable Rust — one folder per model:

```rust
// .zyvor/generated/user/mod.rs
pub struct User;                    // zero-sized entity marker

#[derive(Debug, zyvor::serde::Serialize, zyvor::serde::Deserialize, sqlx::FromRow)]
pub struct UserModel {
    pub id: i32,
    pub name: String,
    pub email: String,
    #[sqlx(rename = "user_bio")]
    pub bio: Option<String>,
    pub created_at: zyvor::DateTime,
    #[serde(skip)]
    pub posts: Vec<PostModel>,
}

impl zyvor::Entity for User {
    type Model = UserModel;
    const TABLE: &'static str = "users";
    const COLUMNS: &'static [zyvor::Column] = &[/* ... */];
}
```

```rust
// .zyvor/generated/user/types.rs
pub struct UserCreate {
    pub name: String,
    pub email: String,
    pub age: i32,
    pub bio: Option<String>,
}

pub struct UserUpdate {
    pub name: Option<String>,
    pub email: Option<String>,
    pub age: Option<i32>,
    pub bio: Option<Option<String>>,   // two layers — see below
    pub created_at: Option<zyvor::DateTime>,
}
```

---

## Usage

### CRUD

```rust
use generated::{User, UserCreate, UserUpdate};
use zyvor::Entity;

// Create — id and created_at are filled by the database
let user = User::create(&db, UserCreate {
    name: "Ali Khan".into(),
    email: "ali@example.com".into(),
    age: 28,
    bio: Some("Rust developer".into()),
}).await?;

// Query — typed fields, chained where_ calls are AND-ed
let users = User::find()
    .where_(User::name.eq("Ali Khan").and(User::age.gte(18)))
    .order_by(User::id.desc())
    .take(20)
    .skip(0)
    .all(&db).await?;

// Partial update — every field must be listed
User::update(&db, user.id, UserUpdate {
    name: Some("Ali Updated".into()),
    bio: Some(Some("Senior Rust dev".into())),
    email: None,          // None = leave unchanged
    age: None,
    created_at: None,
}).await?;

// Delete — returns a row count, not an error
let affected = User::delete(&db, user.id).await?;
```

**Nullable update fields have two `Option` layers:**

| Value | Effect |
|---|---|
| `None` | column omitted from `SET` |
| `Some(Some(v))` | `SET col = v` |
| `Some(None)` | `SET col = NULL` |

Over JSON this is simpler — serde fills absent fields with `None`, so
`PUT /users/1 {"name":"New"}` just works.

### Eager loading

```rust
// One-to-many
let users = User::find().with(User::posts).all(&db).await?;

// Many-to-one — Option<Arc<UserModel>>
let posts = Post::find().with(Post::user).all(&db).await?;

// Many-to-many — Vec<Arc<PostModel>>
let tags = Tag::find().with(Tag::posts).all(&db).await?;

// Two-level nesting
let users = User::find()
    .with_nested(User::posts, |q| q.with(Post::comments))
    .all(&db).await?;
```

Relations **never load implicitly**. Without `.with()`, `posts` is `[]`.

### Transactions

```rust
let mut tx = db.begin().await?;

let user = User::create(&mut tx, input).await?;
User::update(&mut tx, user.id, patch).await?;

tx.commit().await?;   // dropping tx without commit rolls back
```

All CRUD methods and `Query::all` accept `&PgPool` or `&mut Transaction`.

📖 [Runtime API](https://fakhir-israr-200219.github.io/zyvor-doc/api/crud.html) ·
[Axum integration guide](https://fakhir-israr-200219.github.io/zyvor-doc/guides/axum.html)

---

## Runtime features

| Category | Features |
|---|---|
| **Query builder** | `where_` (ANDs), `order_by`, `take`/`skip`, `distinct`, `select`, `group_by`, `having`, `in_subquery` |
| **Joins** | INNER, LEFT, RIGHT, FULL, CROSS, multiple joins |
| **Aggregates** | `count` `sum` `avg` `min` `max`, plus `Query::count()` |
| **Relations** | 1:N, N:1, 1:1, M:M · `.with()` · `.with_nested()` |
| **CRUD** | create / update / delete, single + bulk |
| **Execution** | PostgreSQL, connection pools, transactions |
| **Errors** | typed `zyvor::Error` enum with automatic `23505` / `23503` classification |
| **Types** | `DateTime`, `Decimal`, `JsonValue` wrappers · `Send + Sync` |
| **Safety** | parameterized SQL, explicit NULL semantics, `BindValue` layer |

---

## CLI

| Command | Description |
|---|---|
| `zyvor init` | Scaffold `.zyvor/` — schema template, `.env`, config, `.gitignore` |
| `zyvor dev` | Generate, then watch and regenerate + diff on every save |
| `zyvor migrate --apply` | Apply pending migrations (**creates the database if missing**) |
| `zyvor validate [SCHEMA]` | Lex + parse + validate, no output written |
| `zyvor generate [SCHEMA]` | One-shot entity generation |
| `zyvor migrate [SCHEMA] [OUT]` | Generate migration SQL to a file |

**Database URL resolution:** `--database` flag → `DATABASE_URL` env var →
`.zyvor/.env` → `.zyvor/config.toml`. Passwords are masked in output.

**Migration tracking:** every applied file is checksummed into
`_zyvor_migrations`. Re-runs skip cleanly; editing an applied migration produces
a drift error instead of silent divergence.

📖 [CLI reference](https://fakhir-israr-200219.github.io/zyvor-doc/cli/init.html)

---

## Architecture

```text
.zyvor/schema.zyvor
        ↓
  zyvor-cli  (lexer → parser → validator → generators)
        ↓
  generated Rust  +  migration SQL
        ↓
  zyvor runtime  (query builder → SQL → executor)
        ↓
    PostgreSQL
```

| Crate | Purpose | Install |
|---|---|---|
| [`zyvor`](https://github.com/Fakhir-Israr-200219/zyvor) | Runtime: Entity trait, query builder, CRUD execution | `cargo add zyvor` |
| [`zyvor-cli`](https://github.com/Fakhir-Israr-200219/zyvor-cli) | Toolchain: schema parsing, codegen, migrations | `cargo install zyvor-cli` |

The CLI generates code *for* the runtime. It does not reimplement it.

**Related repositories**

- 📖 [zyvor-doc](https://github.com/Fakhir-Israr-200219/zyvor-doc) — documentation source ([live book](https://fakhir-israr-200219.github.io/zyvor-doc/))
- 🚀 [zyvor-axum-demo](https://github.com/Fakhir-Israr-200219/zyvor-axum-demo) — verified Axum + PostgreSQL example with Postman collection

---

## Verified end-to-end

Tested against a live PostgreSQL instance through an Axum API:

| Test | Result |
|---|---|
| CRUD (create / read / update / delete) | ✅ |
| 1:N eager loading (User → Posts) | ✅ |
| N:1 eager loading (Post → User) | ✅ |
| 1:1 eager loading (User → Profile) | ✅ |
| M:M eager loading (Tag ↔ Posts via pivot) | ✅ |
| 2-level nested loading (User → Posts → Comments) | ✅ |
| Partial update over JSON | ✅ |
| Error handling (404 / 409 / 422) | ✅ |
| Cascade delete | ✅ |
| Auto database creation | ✅ |
| Migration diff detection + idempotent re-apply | ✅ |

**Test suite:** 115 runtime tests + 64 CLI tests passing.
`cargo clippy --all-targets --all-features -- -D warnings` clean.

Reproduce it: [zyvor-axum-demo](https://github.com/Fakhir-Israr-200219/zyvor-axum-demo)

---

## Known limitations

v0.1 has real gaps. The ones you're most likely to hit:

| Limitation | Detail |
|---|---|
| **Comparison operators only on `String` and `Int`** | `eq`/`gt`/`lt` etc. don't exist for `Boolean`, `Float`, `DateTime`, `Decimal`, or **any nullable field**. `is_null()` / `is_not_null()` work on all types. Use raw SQL otherwise |
| **`sqlx` must be 0.8** | version mismatch produces confusing trait-bound errors |
| **Primary key must be `Int` named `id`** | `update`/`delete` emit `WHERE id = $1` literally |
| **`Update` has no `Default` derive** | `..Default::default()` won't compile; list every field |
| **Literal defaults still required in `Create`** | `@default(0)` doesn't make a field optional |
| **Empty update is an error** | all-`None` update returns `Err`, not a no-op |
| **Loaded N:1 relations don't serialize** | back-references are `#[serde(skip)]`-ed — use DTOs |
| **Single `ORDER BY` column** | a second `order_by()` replaces the first |
| **`with_nested` needs a collection relation** | works on `Vec`, not on `Option<Arc<_>>` |
| **`count()` / `fetch_all()` are pool-only** | can't be used inside a transaction |
| **Migration rename detection missing** | a rename becomes DROP + ADD — **review every diff** |
| **PostgreSQL only** | no SQLite / MySQL yet |
| **Memory leak on classified errors** | `From<sqlx::Error>` uses `Box::leak` for `&'static str` fields |

📖 **[Full limitations list](https://fakhir-israr-200219.github.io/zyvor-doc/reference/limitations.html)** — read it before you commit.

---

## Roadmap

### ✅ Done
- [x] Schema language, lexer, parser, validator
- [x] Modular entity generation (per-model folders)
- [x] All four relation types + eager loading
- [x] Nested eager loading (2 levels)
- [x] CRUD + bulk operations + transactions
- [x] Typed error enum with PostgreSQL code classification
- [x] Migration generation, execution, tracking, diffing
- [x] Auto database creation
- [x] Wrapper types (`DateTime`, `Decimal`, `JsonValue`)
- [x] Axum integration verified
- [x] [Documentation book](https://fakhir-israr-200219.github.io/zyvor-doc/)

### 🔜 Next — 0.1.1 (additive)
- [ ] `Default` derive on `Update` structs
- [ ] `count` / `fetch_all` generic over `Acquire`
- [ ] Multi-column `order_by`
- [ ] `migrate status`
- [ ] Populate error payload fields from `db_err.table()` / `.column()`

### 🔜 Later — 0.2.0 (breaking)
- [ ] Comparison operators for `bool`, `f64`, `DateTime`, `Decimal`, `Option<T>`
- [ ] Error enum fields `&'static str` → `String` (removes the leak)
- [ ] Unified error type across queries and CRUD

### 🔜 Backlog
- [ ] Rollback support · column type changes · rename detection
- [ ] VS Code syntax highlighting for `.zyvor`
- [ ] MySQL / SQLite
- [ ] CTE, UNION, FOR UPDATE

---

## Design principles

1. **Schema is the source of truth** — one definition, everything derived
2. **Type-safe without macros** — safety via generated code, not derive syntax
3. **Parameterized SQL always** — user values never interpolated
4. **No hidden magic** — generated code is readable and inspectable
5. **Escape hatches matter** — raw SQL stays available
6. **Works offline** — generate entities without a live database
7. **Honest scope** — limitations documented, not buried

---

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or
  http://www.apache.org/licenses/LICENSE-2.0)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or http://opensource.org/licenses/MIT)

at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall be
dual licensed as above, without any additional terms or conditions.

---

## Acknowledgements

Inspired by [Prisma](https://www.prisma.io/), [Drizzle](https://orm.drizzle.team/),
and the frustration of writing repetitive ORM boilerplate in Rust.