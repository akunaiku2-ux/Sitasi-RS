---
name: repo-readme
description: "Wajib dievaluasi setiap agen SELESAI mengerjakan tugas/PR di SitasiRS. Menentukan apakah README.md (dan diagram .github/assets/*.svg bila arsitektur berubah) harus diperbarui pada commit/PR yang sama, atau dilewati dengan alasan README: N/A. Gunakan sebelum menutup tugas apa pun di repo ini."
license: MIT
metadata:
  version: "1.0"
  repository: "akunaiku2-ux/Sitasi-RS"
---

# repo-readme: sinkronisasi README otomatis

Setiap agen yang menyelesaikan tugas atau PR di repo ini **wajib** menilai skill ini
sebelum selesai, lalu mencatat salah satu baris berikut di ringkasan PR:

- `README: Updated (<bagian yang diubah>)`
- `README: N/A (<alasan singkat>)`

## Matriks klasifikasi perubahan

### MUST UPDATE: perbarui README.md pada commit/PR yang sama

- Fitur yang terlihat pengguna ditambah, dihapus, diganti nama, atau statusnya berubah
  (eksperimental menjadi stabil atau sebaliknya)
- Arsitektur, tata letak modul/crate, protokol, mesin penyimpanan, pipeline, atau alur data berubah.
  Bila demikian, perbarui juga `.github/assets/arch-*.svg` (dan `hero-*.svg` bila identitas berubah):
  maksimal 9 node, pasangan Light/Dark via `<picture>`, animasi CSS `@keyframes` dengan
  `prefers-reduced-motion`, XML valid, tanpa JavaScript/SMIL/objek asing.
- Versi SDK, API, platform, runtime, toolchain, atau target arsitektur berubah
  (contoh: `rust-version` di `Cargo.toml`, target `x86_64-pc-windows-msvc`)
- API publik, flag CLI (`--data-dir`, `--self-check`, `--version`), kunci konfigurasi,
  variabel lingkungan (`PDFIUM_STATIC_LIB_PATH`, `RUSTFLAGS`), izin, atau format artefak rilis berubah
- Jaminan keamanan/privasi, alur auth, enkripsi, telemetri, disclaimer, lisensi, atau atribusi berubah
- Perintah build/test/install terverifikasi berubah, atau versi rilis utama berubah

### SKIP: jangan sentuh README untuk edit trivial

- Refaktor internal murni tanpa perubahan perilaku, API, modul, atau arsitektur
- Perbaikan bug yang mengembalikan perilaku yang sudah terdokumentasi
  (kecuali bila bug itu tercatat sebagai batasan yang diketahui di README)
- Pemformatan kode, komentar, rename variabel internal, perubahan khusus test,
  tweak piksel/padding UI kecil, atau bump dependensi patch yang tidak mengubah kebutuhan
- Catatan draf/WIP, tweak cache CI, atau commit chore

## Aturan edit bedah (cegah bloat dan drift)

1. Edit hanya bagian README/SVG yang terdampak, langsung di tempat. Jangan buat ulang seluruh README.
2. Verifikasi ulang setiap perintah, tautan relatif, jangkar `#heading`, dan pasangan SVG
   (`-dark.svg` + `-light.svg` di dalam blok `<picture>` dengan fallback `<img>`).
3. Dilarang keras: screenshot, video/GIF embed, dinding badge pelangi (maksimal 5 badge),
   spam emoji, klaim tanpa bukti di kode/CI, dan kata-kata marketing kosong.
4. Penulisan mengikuti anti-slop: kalimat langsung dengan subjek manusia, fakta spesifik,
   variasi panjang kalimat, hindari em dash dan kontras formulaic "bukan X, melainkan Y".
5. Token desain SVG wajib mengikuti palet asli di `crates/desktop-ui/src/theme.rs`
   (Light `#FAF9F6/#1A6454`, Dark `#171A19/#57B59C`). Jangan karang palet baru.
6. Setelah edit, jalankan pemeriksaan yang sama dengan workflow
   `.github/workflows/readme-guard.yml`: XML SVG valid, tanpa `<script>`/`on*=`,
   `prefers-reduced-motion` ada pada SVG beranimasi, ukuran SVG <= 80 KB,
   semua path relatif di README ada di repo, dan tidak ada embed `.mp4/.mov/.webm/.gif`.
7. Lapisan pengingat CI bersifat advisory saja. Keputusan akhir tetap di penulis PR
   lewat catatan `README: Updated (...)` atau `README: N/A (...)`.
