# Zyvor

**Schema-driven ORM for Rust — define once, generate everything.**

Zyvor brings Prisma-like developer experience to the Rust ecosystem: a schema file, a CLI, and type-safe generated entities with zero boilerplate macros.

> ⚡ **Status:** Active development. Runtime query builder, relations, CRUD, transactions, nested eager loading, modular code generation, auto database creation, migration diffing, and Axum integration are all functional and tested.

---

## Why Zyvor?

| ORM | DX | Schema-Driven | Relations | Language |
|-----|----|--------------|-----------|----------|
| **Prisma** | ⭐⭐⭐ | ✅ | ✅ Auto | TypeScript |
| **Drizzle** | ⭐⭐⭐ | ✅ | ✅ Easy | TypeScript |
| **SeaORM** | ⭐⭐ | ⚠️ Generated | ⚠️ Manual | Rust |
| **Diesel** | ⭐ | ❌ | ⚠️ Complex | Rust |
| **SQLx** | ⭐ | ❌ | ❌ Manual | Rust |
| **Zyvor** | 🚀 | ✅ | ✅ Auto | Rust |

> **Define your schema once → generate entities + migrations → write type-safe queries.**

---

## Quick Start

```bash
# 1. Install CLI
cargo install zyvor-cli

# 2. Initialize project
zyvor init

# 3. Edit schema (.zyvor/schema.zyvor)
# 4. Watch & auto-generate
zyvor dev

# 5. Apply migrations (auto-creates database!)
zyvor migrate --apply

# 6. Add runtime to your Cargo.toml
cargo add zyvor sqlx tokio serde
```

### Project Structure After Init

```
my-api/
├── Cargo.toml
├── src/main.rs
└── .zyvor/
    ├── schema.zyvor          ← Edit your schema here
    ├── .env                  ← Database URL (protected by .gitignore)
    ├── config.toml           ← Advanced configuration
    ├── generated/            ← Auto-generated modular entities
    │   ├── mod.rs
    │   ├── user/
    │   │   ├── mod.rs        ← Entity + Model + Relations
    │   │   └── types.rs      ← Create + Update structs
    │   ├── post/
    │   │   ├── mod.rs
    │   │   └── types.rs
    │   └── ...
    └── migrations/
        ├── 0001_initial.sql
        └── snapshot.json
```

---

## Schema Language

```rust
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

### Supported Features

- ✅ Scalar types: `Int`, `String`, `Boolean`, `Float`, `DateTime`, `Decimal`, `Json`
- ✅ Nullable fields (`String?`)
- ✅ `@id`, `@unique`, `@default(autoincrement())`, `@default(now())`
- ✅ `@map("column_name")` and `@@map("table_name")`
- ✅ One-to-Many, Many-to-One, One-to-One, Many-to-Many relations
- ✅ `onDelete: Cascade` auto-generated in migrations
- ✅ Explicit pivot tables with `@@unique` constraints

---

## Generated Code

Zyvor generates **modular, readable Rust** — no hidden macros:

```rust
// .zyvor/generated/user/mod.rs
pub struct User;

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct UserModel {
    pub id: i32,
    pub name: String,
    pub email: String,
    #[sqlx(rename = "user_bio")]
    pub bio: Option<String>,
    // ... relations, fields
}

impl Entity for User {
    type Model = UserModel;
    const TABLE: &'static str = "users";
    const COLUMNS: &'static [Column] = &[...];
}

// Type-safe field access
User::name.eq("Ali")
User::id.gt(10)
```

```rust
// .zyvor/generated/user/types.rs
pub struct UserCreate { pub name: String, pub email: String, pub age: i32, pub bio: Option<String> }
pub struct UserUpdate { pub name: Option<String>, pub email: Option<String>, pub bio: Option<Option<String>> }
```

---

## Usage

### CRUD Operations

```rust
use generated::{User, UserCreate, UserUpdate, UserModel};
use zyvor::Entity;

// Create
let user = User::create(&db, UserCreate {
    name: "Ali".into(), email: "ali@test.com".into(), age: 28, bio: None,
}).await?;

// Query with conditions
let users = User::find()
    .where_(User::name.eq("Ali").and(User::age.gte(18)))
    .order_by(User::id.desc())
    .take(20)
    .all(&db).await?;

// Partial update (None = skip, Some(None) = SET NULL)
User::update(&db, user.id, UserUpdate {
    name: Some("Updated".into()), bio: None, ..Default::default()
}).await?;

// Delete
User::delete(&db, user.id).await?;
```

### Eager Loading

```rust
// Single-level (1:N)
let users = User::find().with(User::posts).all(&db).await?;

// Nested (2-level: User → Posts → Comments)
let users = User::find()
    .with_nested(User::posts, |q| q.with(Post::comments))
    .all(&db).await?;

// Many-to-Many
let tags = Tag::find().with(Tag::posts).all(&db).await?;
```

### Transactions

```rust
let mut tx = db.begin().await?;
let user = User::create(&mut tx, input).await?;
User::update(&mut tx, user.id, update).await?;
tx.commit().await?;
```

---

## Runtime Features

| Category | Features |
|----------|----------|
| **Query Builder** | WHERE, ORDER BY, LIMIT/OFFSET, DISTINCT, GROUP BY, HAVING, IN, Subqueries |
| **Joins** | INNER, LEFT, RIGHT, FULL, CROSS, Multiple joins |
| **Aggregates** | COUNT, SUM, AVG, MIN, MAX |
| **Relations** | 1:N, N:1, 1:1, M:M, Eager loading, Nested loading |
| **CRUD** | Create/Read/Update/Delete (single + bulk) |
| **Execution** | PostgreSQL, Connection pools, Transactions |
| **Types** | DateTime, Decimal, JsonValue wrappers, Send + Sync |
| **Safety** | Parameterized SQL, NULL semantics, BindValue layer |

---

## CLI Commands

| Command | Description |
|---------|-------------|
| `zyvor init` | Scaffold `.zyvor/` with schema template, .env, config |
| `zyvor dev` | Watch mode — auto-regenerate on schema change |
| `zyvor migrate --apply` | Apply migrations (**auto-creates database if missing**) |
| `zyvor validate` | Validate schema without generating |
| `zyvor generate` | One-shot entity generation |

### Configuration Priority

CLI argument > `.env` file > `config.toml`

---

## Architecture

```
.zyvor/schema.zyvor
         ↓
    zyvor-cli (parser + generator)
         ↓
  Generated Modular Entities + Migration SQL
         ↓
    zyvor runtime (query + CRUD + execution)
         ↓
      PostgreSQL
```

| Crate | Purpose | Install |
|-------|---------|---------|
| [`zyvor`](https://crates.io/crates/zyvor) | Runtime: Entity trait, Query builder, CRUD execution | `cargo add zyvor` |
| [`zyvor-cli`](https://crates.io/crates/zyvor-cli) | CLI: Schema parsing, code generation, migrations | `cargo install zyvor-cli` |

---

## Verified End-to-End

All 21 Axum integration tests passing:

| Test | Status |
|------|--------|
| CRUD (Create/Read/Update/Delete) | ✅ |
| 1:N Eager Loading (User → Posts) | ✅ |
| N:1 Eager Loading (Post → User) | ✅ |
| 1:1 Eager Loading (User → Profile) | ✅ |
| M2M Eager Loading (Tag ↔ Posts) | ✅ |
| 2-Level Nested Loading | ✅ |
| Error Handling (404/409/422) | ✅ |
| Cascade Delete | ✅ |
| Auto Database Creation | ✅ |
| Migration Diff Detection | ✅ |

**Test Suite:** 64 CLI tests + 115 runtime tests — all passing, clippy clean.

---

## Roadmap

### ✅ Complete
- [x] Schema language + parser + validator
- [x] Modular entity generation (per-model folders)
- [x] All relation types (1:N, N:1, 1:1, M:M)
- [x] CRUD + bulk operations + transactions
- [x] Nested eager loading (2+ levels)
- [x] Migration generation + execution + diffing
- [x] Auto database creation
- [x] Axum integration verified
- [x] Wrapper types (DateTime, Decimal, JsonValue)

### 🔜 Next
- [ ] Rollback support
- [ ] mdbook documentation
- [ ] VS Code syntax highlighting for `.zyvor`
- [ ] MySQL / SQLite support
- [ ] CTE, UNION, FOR UPDATE
- [ ] ORM-level error types

---

## Design Principles

1. **Schema is the source of truth** — one definition, derived everything
2. **Type-safe without macros** — compile-time safety via generated code
3. **Parameterized SQL always** — no string interpolation of user values
4. **No hidden magic** — generated code is readable, inspectable Rust
5. **Escape hatches matter** — raw SQL remains available when needed
6. **Works offline** — generate entities without a live database

---

## License

MIT OR Apache-2.0

---

## Acknowledgements

Inspired by [Prisma](https://www.prisma.io/), [Drizzle](https://orm.drizzle.team/), and the frustration of writing repetitive ORM boilerplate in Rust.
```

