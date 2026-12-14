# 02 - minigrep

Versi mini dari `grep`: mencari kata di dalam file lewat command line. Dibuat untuk **belajar Rust**.

## Contoh Pemakaian yang Ditargetkan

```
cargo run -- <kata> <path-file>
cargo run -- rust catatan.txt
```

## Checklist Progres

Centang setelah **kamu sendiri** menyelesaikannya.

### Tahap 1: Argumen
- [x] Membaca kata dan path file dari argumen
- [x] Pesan yang jelas kalau argumen kurang

### Tahap 2: Baca file
- [x] Membaca isi file
- [x] Menangani file yang tidak ada dengan `Result` dan `?`

### Tahap 3: Pencarian
- [x] Fungsi pencarian yang terpisah dari I/O
- [x] Mengembalikan baris yang cocok tanpa menyalin teks (lifetime)

### Tahap 4: Fitur
- [x] Menampilkan nomor baris
- [x] Opsi abaikan huruf besar/kecil

### Tahap 5: Test
- [x] Unit test untuk fungsi pencarian
- [x] Test untuk kasus tidak ada yang cocok

### Tahap 6: clap dan regex
- [x] Parsing argumen dengan `clap`
- [x] Pencarian dengan `regex`
- [x] Custom error `enum` dan trait `From`

### Tahap 7: Rapikan
- [x] Memecah kode ke modul
- [x] `cargo clippy` bersih dan `cargo fmt` diterapkan
