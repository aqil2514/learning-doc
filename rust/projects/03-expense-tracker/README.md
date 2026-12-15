# 03 - Expense Tracker

Pencatat pengeluaran lewat command line, dengan data disimpan di database SQLite. Dibuat untuk **belajar Rust**.

## Contoh Pemakaian yang Ditargetkan

```
cargo run -- add 25000 makan "Nasi goreng"
cargo run -- list
cargo run -- list --category makan
cargo run -- report --month 2026-12
```

## Tujuan Belajar

- Memakai crate yang lebih besar (`rusqlite`) dan membaca dokumentasinya
- Menjalankan SQL dari Rust, termasuk parameter yang aman
- `Option` untuk kolom kosong, `enum` yang diubah dari dan ke teks
- Iterator untuk laporan (`filter`, `map`, `sum`, pengelompokan)
- Custom error dengan `From<rusqlite::Error>`
- Test dengan database in-memory

## Cara Menjalankan

```
cargo run -- <perintah>
cargo test
cargo clippy
```

## Checklist Progres

Centang setelah **kamu sendiri** menyelesaikannya.

### Tahap 1: Model data
- [x] `struct Expense` (jumlah, kategori, tanggal, catatan)
- [x] `enum` kategori
- [x] Memilih tipe untuk uang dan menjelaskan alasannya

### Tahap 2: SQLite dan add
- [x] Menambah `rusqlite` dan memastikan `cargo build` berhasil
- [x] Membuka koneksi dan membuat tabel
- [x] Perintah `add` dengan parameter SQL yang aman

### Tahap 3: Baca data
- [ ] Perintah `list`
- [ ] Filter per kategori atau bulan
- [ ] Kolom kosong ditangani dengan `Option`

### Tahap 4: Laporan
- [ ] Total keseluruhan
- [ ] Total per kategori memakai iterator
- [ ] Tampilan laporan yang rapi

### Tahap 5: clap
- [ ] Subcommand `add`, `list`, `report`
- [ ] Menu bantuan `--help`

### Tahap 6: Error handling
- [ ] Custom error `enum`
- [ ] `From<rusqlite::Error>`
- [ ] Pesan error yang jelas untuk pengguna

### Tahap 7: Test dan rapikan
- [ ] Test dengan database in-memory
- [ ] Memisahkan logika dari akses database
- [ ] Memecah kode ke modul
- [ ] `cargo clippy` bersih dan `cargo fmt` diterapkan
- [ ] File `*.db` masuk `.gitignore`

### Tahap 8 (opsional): Pengembangan
- [ ] Edit dan hapus pengeluaran
- [ ] Ekspor ke CSV
- [ ] Anggaran per kategori

## Catatan
Aturan kerja dengan AI sebagai tutor ada di [CLAUDE.md](CLAUDE.md).
