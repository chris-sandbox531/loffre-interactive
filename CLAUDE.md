# loffre-interactive

## Description

Expérience web interactive — un visiteur ouvre une URL, regarde un court-métrage de 2-2,5 minutes, répond vocalement à une question posée par une IA, et la classification de sa réponse détermine laquelle des 5 fins est jouée.

## Purpose

Œuvre artistique pour hackathon. L'objectif est de livrer une expérience fiable à 100 % à chaque session, avec un coût plafonné et un accès public avec fallbacks dégradés. Le système ne doit jamais planter pour une erreur API ou de parsing.

## Tech Stack

- Language (backend): Rust
- Framework (backend): Axum
- Language (frontend): HTML / JavaScript vanilla (sans build step, sans bundler)
- Reverse proxy: nginx
- Containerisation: Docker + docker-compose
- Stockage médias: Cloudflare R2 (bucket public, custom domain)
- Transcription: OpenAI Whisper API (modes public et fallback-low)
- Classification: Claude Haiku via Anthropic API (mode public), classifieur local par mots-clés (modes dégradés)
- VAD client: Silero VAD compilé en WebAssembly

## Modes de fonctionnement

Piloté par la variable d'env `MODE` :

| Mode | Whisper | Classifieur | Coût/session |
|---|---|---|---|
| `public` | API OpenAI | Claude Haiku | ~0,0015 $ |
| `fallback-low` | API OpenAI | mots-clés local | ~0,001 $ |
| `fallback-zero` | whisper.cpp WASM (navigateur) | mots-clés local | 0 |
| `offline` | aucun | aléatoire pondéré | 0 |

Le mode `offline` doit fonctionner sans aucune clé API ni vrai asset — `docker compose up` doit lever la stack immédiatement avec les placeholders.

## Architecture

```
Navigateur → nginx → Axum (/api/classify)
                          ↓
                    Whisper API + Claude Haiku
Médias (vidéos, audio) ← Cloudflare R2 (custom domain)
```

Endpoint principal : `POST /api/classify` — reçoit un blob audio en multipart, retourne `{ branch, gender }`.

Machine à état frontend : `INTRO → QUESTION → LISTENING → CLASSIFYING → BEAT? → BRANCH → END`

## Conventions

### Toolchain

- Format all code with `rustfmt` before committing (`cargo fmt`)
- Lint with `clippy` and fix all warnings before committing (`cargo clippy -- -D warnings`)
- Use `cargo test` to run the full test suite

### Naming

| Element | Convention | Example |
|---|---|---|
| Functions, methods, variables, modules, crates | `snake_case` | `fn parse_record()` |
| Types, structs, enums, traits | `PascalCase` | `struct CustomerRecord` |
| Constants, statics | `SCREAMING_SNAKE_CASE` | `const MAX_RETRIES: u32 = 3` |
| Files and directories | `snake_case` | `customer_record.rs` |

### Error Handling

- Never use `unwrap()` or `expect()` in production code — only in tests or clearly justified cases (with a comment explaining why)
- Propagate errors with the `?` operator
- Define custom error types with the `thiserror` crate for library/domain code
- Use the `anyhow` crate for application-level error handling where precise error types are not needed

### Ownership & Memory

- Prefer borrowing (`&T`, `&mut T`) over cloning unless ownership is genuinely required
- Avoid unnecessary heap allocations — use `&str` instead of `String` for function parameters when the function does not need to own the string
- Use `Arc<Mutex<T>>` or `Arc<RwLock<T>>` for shared mutable state across threads; prefer `RwLock` when reads are frequent

### Code Style

- Prefer iterator chains over manual `for` loops when it improves clarity
- Prefer `match` over chains of `if let` for exhaustive pattern matching
- Use `derive` macros liberally: `Debug`, `Clone`, `PartialEq`, `Eq`, `Hash` where appropriate
- Avoid deeply nested code — extract into functions or use early returns
- Keep functions short and focused on a single responsibility

### Project Structure

```
src/
  main.rs          # Binary entry point
  lib.rs           # Library root
  <module>/
    mod.rs
tests/
Cargo.toml
Cargo.lock         # committed (binary crate)
```

### Dependencies

- Pin to a major version in `Cargo.toml` (`thiserror = "2"`, not `thiserror = "*"`)
- Justify each added dependency — prefer stdlib solutions for simple problems

### Documentation

- Write `///` doc comments for all public functions, types, and modules
- Use `//!` at the top of each module file to describe the module's purpose

### Testing

- Place unit tests at the bottom of the file they test, inside a `#[cfg(test)]` module
- Place integration tests in the `tests/` directory
- Name tests descriptively: `test_<what>_<expected_outcome>`

### Async

- Use `tokio` as the async runtime
- Prefer `async/await` syntax over raw futures
- Avoid blocking calls inside async functions — use `tokio::task::spawn_blocking` for CPU-heavy work

## Git Workflow

- Default branch: `main` — protected, no direct push allowed
- All development happens on feature branches
- Changes are merged via GitLab Merge Requests
- Branch naming: `feature/<topic>`, `fix/<topic>`, `chore/<topic>`

## Project Structure

```
/
├── README.md
├── docker-compose.yml
├── docker-compose.local.yml
├── .env.example
├── Dockerfile               ← backend Axum
├── backend/                 ← source Rust / Axum
│   ├── Cargo.toml
│   └── src/
├── frontend/                ← page HTML statique
│   └── index.html
├── nginx/
│   └── nginx.conf
├── assets/
│   ├── placeholder/         ← vidéos courtes pour le mode offline
│   └── README.md
└── docs/
    ├── architecture.md
    └── prompts.md
```
