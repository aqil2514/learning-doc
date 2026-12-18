# CLAUDE.md

Folder belajar Rust berbasis project. Tiap project adalah crate sendiri (`cargo new`) dengan nama berprefiks nomor urut, misalnya `01-todo-cli/`.

## Daftar Ide Project

### Level 1: Dasar (ownership, struct, enum, error handling)
1. Guessing game / number guesser: input/output, loop, `match`
2. Temperature & unit converter (CLI): fungsi, `enum`, parsing argumen
3. To-do list CLI: `struct`, `Vec`, simpan ke JSON (`serde`), `Result` dan `?`
4. Kalkulator ekspresi: tokenizer dan parser sederhana
5. Word counter / mini `wc`: baca file, `HashMap`, iterator

### Level 2: Menengah (trait, generics, lifetime, crate ekosistem)
6. Mini `grep` (`minigrep`): `clap`, regex, error handling
7. Password generator & manager: enkripsi sederhana, CLI
8. Expense tracker: SQLite (`rusqlite`), laporan per kategori
9. File organizer: rapikan folder berdasarkan ekstensi (`std::fs`, `walkdir`)
10. Markdown to HTML converter: parsing, trait, testing
11. Web scraper: `reqwest`, `scraper`, async dasar (`tokio`)

### Level 3: Web & jaringan (async, concurrency)
12. REST API (Axum/Actix): CRUD, PostgreSQL (`sqlx`), JWT
13. URL shortener: API, database, redirect
14. Chat server TCP/WebSocket: `tokio`, channel, `Arc<Mutex>`
15. HTTP server dari nol di atas `TcpListener`
16. Web app fullstack dengan Leptos/Yew (WASM)

### Level 4: Sistem & lanjutan
17. Key-value store (mini Redis)
18. Interpreter bahasa mini (*Crafting Interpreters*)
19. Mini database / B-tree
20. Task runner / job queue dengan thread pool sendiri
21. Emulator CHIP-8
22. Game 2D dengan Bevy

## Urutan yang Disarankan
#3 To-do CLI → #6 minigrep → #8 Expense tracker → #12 REST API

## Struktur Folder
```
projects/
├── 01-todo-cli/
├── 02-minigrep/
└── 03-expense-tracker/
```
Alternatif: satu Cargo workspace untuk berbagi dependency.

## Status
- `01-todo-cli`: selesai (2026-12-13), tahap 9 opsional dilewati.
- `02-minigrep`: selesai (2026-12-14).
- `03-expense-tracker`: selesai (2026-12-18), tahap 8 opsional dilewati.
- Project lain belum dimulai.
