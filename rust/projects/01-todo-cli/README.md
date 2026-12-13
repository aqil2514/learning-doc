# 01 - To-do CLI

Aplikasi to-do list berbasis command line, ditulis dengan Rust. Project ini dibuat untuk **belajar Rust**, bukan untuk dipakai sebagai produk.

## Tentang Project

Program ini dijalankan dari terminal untuk mengelola daftar tugas. Contoh pemakaian:

```
cargo run -- add "Belajar ownership"
cargo run -- list
cargo run -- done 1
cargo run -- remove 1
cargo run -- --help
```

- `done` dan `remove` boleh tanpa id; program akan menanyakannya.
- Id adalah angka di dalam kurung pada output `list`, bukan nomor urut di depan.
- Data tugas disimpan ke `tasks.json` di folder tempat program dijalankan, jadi tidak hilang saat program ditutup.

**Status:** selesai (tahap 1 sampai 8). Tahap 9 (opsional) tidak dikerjakan.

## Struktur Kode

| File | Isi |
|---|---|
| `src/main.rs` | Alur program: parse argumen, muat data, jalankan perintah, simpan, tangani error |
| `src/command.rs` | Definisi argumen CLI (`clap`) |
| `src/tasks.rs` | `struct Task`, logika `add`/`list`/`done`/`remove`, unit test |
| `src/storage.rs` | Baca dan tulis JSON |
| `src/error.rs` | `enum TaskError` dan pesannya |

## Tujuan Belajar

Lewat project ini kamu akan berlatih:

- `struct` dan `enum`, serta pattern matching dengan `match`
- `Option` dan `Result`, serta operator `?`
- Ownership dan borrowing (termasuk `&mut`)
- Koleksi `Vec` dan iterator
- Membaca dan menulis file, serta serialisasi JSON dengan `serde`
- Parsing argumen CLI dengan `clap`
- Memecah kode ke modul, menulis unit test, dan memakai `cargo clippy`

## Cara Menjalankan

```
cargo run -- <perintah>
cargo test
cargo clippy
```

## Checklist Progres

Centang setiap tahap setelah **kamu sendiri** menyelesaikannya.

### Tahap 1: Hello CLI
- [x] Membaca argumen dengan `std::env::args`
- [x] Mencetak perintah yang diterima

### Tahap 2: Model data
- [x] Membuat `struct Task` (id, judul, selesai)
- [x] Menyimpan tugas di `Vec<Task>`

### Tahap 3: Add dan list
- [x] Perintah `add`
- [x] Perintah `list`

### Tahap 4: Done dan remove
- [x] Perintah `done` (mengubah status tugas)
- [x] Perintah `remove`
- [x] Menangani id yang tidak ditemukan dengan `Option`/`Result`

### Tahap 5: Error handling
- [x] Membuat custom error `enum`
- [x] Memakai operator `?`
- [x] Pesan error yang jelas untuk pengguna

### Tahap 6: Persistensi
- [x] Menyimpan tugas ke file JSON
- [x] Memuat tugas saat program dimulai
- [x] Memakai `serde` dan `serde_json`

### Tahap 7: Parsing argumen dengan clap
- [x] Mengganti parsing manual dengan `clap`
- [x] Subcommand `add`, `list`, `done`, `remove`
- [x] Menu bantuan `--help` otomatis

### Tahap 8: Kualitas kode
- [x] Memecah kode ke modul (`mod`)
- [x] Menulis unit test
- [x] `cargo clippy` bersih tanpa warning
- [x] `cargo fmt` diterapkan

### Tahap 9 (opsional, dilewati): Pengembangan
- [ ] Prioritas tugas
- [ ] Tenggat waktu
- [ ] Filter (selesai / belum)
- [ ] Output berwarna

## Catatan
Aturan kerja dengan AI sebagai tutor ada di [CLAUDE.md](CLAUDE.md).
