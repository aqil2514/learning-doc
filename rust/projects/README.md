# Belajar Rust Berbasis Project

Kumpulan project kecil untuk belajar Rust, dikerjakan satu per satu dari yang paling dasar. Kodenya ditulis sendiri, AI hanya berperan sebagai tutor.

## Progres

| Folder | Project | Konsep utama | Status |
|---|---|---|---|
| [01-todo-cli](01-todo-cli/) | To-do list CLI | `struct`, `enum`, `Result`, `serde`, `clap`, modul, unit test | Selesai (2026-12-13), tahap 9 opsional dilewati |
| [02-minigrep](02-minigrep/) | Mini `grep` | lifetime, trait, generics, `clap`, `regex` | Selesai (2026-12-14) |
| [03-expense-tracker](03-expense-tracker/) | Pencatat pengeluaran | `rusqlite`, SQL, iterator, `Option`, error `From` | Selesai (2026-12-18), tahap 8 opsional dilewati |

## Urutan Belajar

1. To-do list CLI (selesai)
2. Mini `grep` (`minigrep`) (selesai)
3. Expense tracker dengan SQLite (selesai)
4. REST API dengan Axum atau Actix (berikutnya)

Daftar lengkap 22 ide project ada di [CLAUDE.md](CLAUDE.md).

## Cara Menjalankan

Tiap project adalah crate sendiri, jadi masuk dulu ke foldernya:

```
cd 01-todo-cli
cargo run -- --help
cargo test
cargo clippy
```

## Membuat Project Baru

Nama package Rust tidak boleh diawali angka, jadi nama package diisi lewat `--name`:

```
cargo new 02-minigrep --name minigrep
```
