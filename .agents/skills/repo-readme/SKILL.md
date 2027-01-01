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

## Sidik jari identitas repo ini (terkunci, jangan diganti gaya lain)

- **Layout Archetype:** A. Epistolary / Intimate Letter. Surat pembuka pendek yang intim,
  lead-in puitis satu baris di atas tabel teknis yang tajam, spesifikasi tetap dingin dan faktual.
- **SVG Visual Motif:** garis folio (ruling notebook) + pita pembatas buku (bookmark ribbon) aksen
  yang bergeser pelan. Hero, arch, flow, dan divider semuanya memakai motif ini. Jangan kembali ke
  banner kotak generik dengan titik-titik dekoratif.
- **Palet (dari `crates/desktop-ui/src/theme.rs`, palet Naskah):**
  Light `#FAF9F6` / `#F1EFEA` / `#DEDAD0` / `#1C211F` / aksen `#1A6454`;
  Dark `#171A19` / `#1E2221` / `#2E3432` / `#DFE4E1` / aksen `#57B59C`.
- **Voice Persona:** bucin yang diam-diam setia dan protektif, melankolis 0.7 / playful 0.3.
  Ritme: kalimat panjang yang bernapas, lalu satu kalimat pendek yang jatuh pelan.
  Prosa dramatis dan puitis dengan majas yang tumbuh dari fitur nyata repo ini, tetap alami dan tidak memaksa.
- **Pronoun Style:** sapaan `kamu` yang intim sepanjang README. Kata ganti orang pertama tunggal
  dilarang keras di prosa README. Bahasa Indonesia non-formal yang natural dan lebih lisan.
  Hindari titik dua di kalimat prosa README. Identitas teknis, nama crate, flag CLI, dan perintah tidak diterjemahkan.
- **Core Domain Metaphors (berakar di fitur nyata repo ini):**
  1. Field sitasi asli tinggal di tengah kalimat dan ikut berpindah bersama dokumen
     (`wdFieldAddin = 81`, Traveling Library, `ADDIN CSL_CITATION`).
  2. Semua ingatan tinggal di folder `data/` di samping `.exe`, bisa dibawa pulang,
     tidak menitip ke server asing (mode portabel, SQLite lokal, tanpa telemetri).
  3. Setiap perubahan Word dibungkus `UndoRecord`: ketikan yang keliru selalu bisa ditarik kembali.
  4. `Alt+M` bersikap sopan: hanya menyala saat `WINWORD.EXE` di depan, diam untuk aplikasi lain.
  5. Lencana retraksi berkata pelan bahwa artikel yang dipegang sudah ditarik penerbitnya.
  6. Auditor menyusuri `.docx` dan menghitung field sitasi yang masih hidup.

### DO / DON'T suara repo ini

- DO: "Field itu ikut berpindah saat dokumenmu disalin ke laptop lain, karena data sitasi tinggal di dalam fieldnya sendiri."
- DON'T: "SitasiRS menghadirkan pengalaman sitasi tanpa batas di era digital." (gombal generik, gagal uji tukar nama)
- DO: "Pukul sebelas lewat, draf masih separuh jalan. Kursor berkedip sendirian, menunggu seseorang yang mulai lupa sumbernya sendiri."
- DON'T: "Selanjutnya, perlu dicatat bahwa SitasiRS merupakan sebuah solusi pengelolaan referensi yang mana hal ini memungkinkan kamu untuk..." (kalke birokratis/penerjemah)
- DO: "Lebih baik mendengarnya dari aplikasi sendiri daripada dari penguji sidang."
- DON'T: "Bukan sekadar aplikasi, melainkan teman setia yang menemani setiap langkahmu!!!" (klise banned)

### Protect-list seam

Saat mengedit prosa, strip hanya kebiasaan mesin: kata buzzword, klise gombal AI Indonesia,
kalke "yang mana"/"di mana", konektor birokratis, em dash berlebihan, CTA formulaic.
JANGAN ratakan suara intimnya: sapaan `kamu`, ritme tidak rata, metafora domain di atas,
dan kalimat pendek yang jatuh pelan adalah bagian dari suara repo ini dan dilindungi.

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
