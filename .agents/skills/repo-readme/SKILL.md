---
name: repo-readme
description: "Wajib dievaluasi setiap agen SELESAI mengerjakan tugas/PR di SitasiRS. Menentukan apakah README.md (dan diagram .github/assets/*.svg bila arsitektur berubah) harus diperbarui pada commit/PR yang sama, atau dilewati dengan alasan README: N/A. Gunakan sebelum menutup tugas apa pun di repo ini."
license: MIT
metadata:
  version: "1.8"
  repository: "akunaiku2-ux/Sitasi-RS"
---

# repo-readme: sinkronisasi README dan aset visual

Setiap agen yang menyelesaikan tugas atau PR di repo ini **wajib** menilai skill ini
sebelum selesai, lalu mencatat salah satu baris berikut di ringkasan PR:

- `README: Updated (<bagian yang diubah>)`
- `README: N/A (<alasan singkat>)`

Skill ini adalah lapisan pertama dari tiga lapisan penjaga identitas repo. Lapisan kedua
adalah paragraf wajib di `AGENTS.md` yang selalu ikut terbaca oleh agen. Lapisan ketiga
adalah `.github/workflows/readme-guard.yml` yang memeriksa aset secara mekanis pada setiap
PR. Bila ketiganya bertentangan, urutannya jelas. Sidik jari di bawah menang atas selera
pribadi, dan workflow hanya menjaga kerusakan teknis, bukan selera.

## Sidik jari identitas repo ini (terkunci, jangan diganti gaya lain)

- **Layout Archetype:** A. Epistolary / Intimate Letter. Surat pembuka pendek yang intim,
  lead-in puitis satu baris di atas tabel teknis yang tajam, spesifikasi tetap dingin dan faktual.
- **SVG Visual Motif (v1.7):** garis folio (ruling notebook) + pita pembatas buku (bookmark ribbon)
  aksen yang bergeser pelan, plus kurung field sitasi `ADDIN CSL_CITATION` yang bernapas. Sejak v1.7
  motif itu dibawa oleh set ikon monoline `24 x 24` yang digambar sendiri di dalam `<style>` yang
  sama, dengan `stroke-linecap` dan `stroke-linejoin` bulat, tebal `1.7` sampai `2.0`, tanpa `fill`,
  dan tanpa rujukan ke luar repositori. Kosakata ikonnya terkunci, yaitu `doc`, `clipboard`,
  `archive`, `search`, `book`, `lock`, `shield`, `glasses`, `alert`, `bolt`, `quill`, `ribbon`,
  `folder`, `db`, `eye`, `brackets`, `calendar`, dan `package`. Ikon selalu mewakili benda nyata di
  repo ini, misalnya `brackets` untuk field sitasi, `db` untuk SQLite, `eye` untuk pratinjau PDF,
  `lock` untuk `config.toml` dan `instance.lock`, `package` untuk arsip portabel. Jangan kembali ke
  banner kotak generik dengan titik-titik dekoratif, gradien pelangi, ilustrasi stok, atau emoji.
- **Bentuk poster (v1.8):** semua aset berkanvas `640px` supaya utuh di layar ponsel. Enam pasang
  aset, yaitu hero `640 x 640`, arch `640 x 880`, flow `640 x 760`, divider `640 x 32`,
  vox `640 x 760`, dan vault `640 x 640`. Kanvas ditetapkan supaya tidak ada lajur kosong lebih
  dari `40px` di dalam gambar, dan semua konten duduk di dalam `x=40` sampai `x=600`. Jangan kembali ke kanvas
  lanskap `960px`; pada kolom ponsel selebar ~340px, kartu 960px menyusut ke 0,35x dan labelnya
  jadi tekstur. Tata letak vertikal, kartu penuh atau dua kolom maksimal, dan rapat ke bawah.
  Di README, kartu dilampirkan dengan `width="640"` supaya di laptop tidak melar melebihi ukuran
  aslinya, sementara di ponsel ia mengisi kolom.
- **Palet aset README (v1.7, empat keluarga pastel):** delapan warna hex per berkas, sisanya lahir
  dari opacity dan tumpukan bentuk, bukan hex baru. Tiga netral, satu tinta, dan empat keluarga
  warna yang semuanya cukup gelap untuk teks. Light kanvas `#FBF7F2`, panel `#EDF3EE`, garis rambut
  `#E4DCD2`, tinta `#2F3634`, pine `#3A6C5E`, rose `#A85563`, ochre `#8F6326`, mist `#4E7093`. Dark
  kanvas `#1B2023`, panel `#232B2D`, garis rambut `#364043`, tinta `#E7EDEA`, pine `#9ACFB9`, rose
  `#D9A0A7`, ochre `#E0B77F`, mist `#A3BEDC`. Kontras tiap keluarga di Light terhadap kanvas, pine
  5,7:1, rose 4,8:1, ochre 5,0:1, mist 4,9:1, dan tinta 11,6:1 di Light serta 13,9:1 di Dark. Di Dark
  keempatnya di atas 7,4:1. Karena keempatnya lolos 4,5:1, teks berwarna keluarga diizinkan, tetapi
  tetap dengan disiplin. Satu kartu hanya memakai satu keluarga sebagai warna judul, ikon, dan
  tintnya, dan tint itu beropasitas `0.14` sehingga kontras judul di atas tintnya sendiri masih di
  atas 4,3:1. Tidak ada warna neon, ungu, atau gradien pelangi. Palet aplikasi di
  `crates/desktop-ui/src/theme.rs` tidak diubah; palet ini hanya untuk aset `.github/assets/*.svg`.
  Kekayaan warna datang dari empat lapis. Pertama, tint panel beropasitas `0.14` di belakang isi
  kartu. Kedua, tiap keluarga punya watak sendiri yang dipegang konsisten di seluruh aset, pine
  untuk mesin dan penyimpanan, mist untuk jalur sitasi dan lapisan baca, ochre untuk jalur pustaka
  dan keluaran, rose untuk jalur balik dan penanda peringatan. Ketiga, konektor, penanda panah,
  lampu simpul, paket, dan cincin memakai warna keluarga jalurnya. Keempat, dua gradasi radial
  pastel lembut di kanvas dan satu di antaranya bergerak pelan.
- **Voice Persona:** bucin yang diam-diam setia dan protektif, melankolis 0.7 / playful 0.3.
  Ritme: kalimat panjang yang bernapas, lalu satu kalimat pendek yang jatuh pelan.
  Prosa dramatis dan puitis dengan majas yang tumbuh dari fitur nyata repo ini, tetap alami dan tidak memaksa.

### Aturan suara yang tidak bisa dinegosiasikan

1. **Kata ganti orang pertama tunggal dilarang**, dalam bentuk apa pun, di prosa README maupun di
   dalam `<text>` SVG. Pola terlarang `\b(aku|akulah|akupun|diriku)\b` harus berjumlah nol, tanpa
   pengecualian, termasuk di dalam kutipan dan tabel.
2. **Titik dua dilarang di prosa.** Berlaku untuk judul, paragraf, butir daftar, alert `> [!NOTE]`,
   caption, dan teks di dalam SVG. Yang dikecualikan hanya bagian mesin, yaitu URL, blok kode,
   YAML, izin berkas (`0600`, `dpapi:<hex>`), serta atribut CSS/XML.
3. **Sapaan tetap `kamu`.** Bahasa Indonesia non-formal yang lisan, bukan bahasa surat dinas.
   Identitas teknis, nama crate, flag CLI, nama field Word, dan perintah tidak diterjemahkan.
4. **Nol emoji dekoratif.** Ikon vektor di aplikasi tidak pernah dipindahkan ke README.
5. **Nol klise.** Daftar larangan mencakup `tanpa batas`, `revolusioner`, `solusi terbaik`,
   `mudah digunakan`, `user-friendly`, `seamless`, `cutting-edge`, `game-changer`, `next-gen`,
   `ekosistem`, `sinergi`, `bukan sekadar aplikasi melainkan`, dan kalke `yang mana` atau `di mana`.
6. **Nol klaim tanpa bukti.** Angka, status `implemented`, dan tautan run CI harus bisa diperiksa.
   Status yang hanya lolos mock tetap ditulis `needs-manual-uat` dan tidak pernah dinaikkan.

### Kontrak gerak untuk aset SVG

Animasi hanya boleh memakai satu blok `<style>` dengan CSS `@keyframes`. Tidak ada `<script>`,
`foreignObject`, atribut `on*`, SMIL (`<animate>`), webfont, maupun rujukan ke luar repositori.

| Peran | Kelas | Durasi dan easing | Perilaku |
| --- | --- | --- | --- |
| Garis folio menggambar diri | `.draw` | `4.2s` `cubic-bezier(.22,.61,.36,1)` | `stroke-dashoffset` dari `1000` ke nol, sekali jalan, lalu diam. Nilai `1000` harus lebih panjang dari garis terpanjang |
| Manik cahaya menyusur garis | `.bead` / `.bead-b` / `.bead-c` | `7.4s`, `9.1s`, `8.2s` `cubic-bezier(.37,0,.63,1)` | `translateX` dengan jarak tertulis di keyframe (`beadGlide`, `beadGlideB`, `beadGlideC`), periode berbeda supaya sesekali berpapasan |
| Kurung field bernapas | `.breathe` | `6.2s` `cubic-bezier(.37,0,.63,1)` | opasitas `0.55` sampai `1` plus skala `1.00` ke `1.016`, tetap di bawah ambang memikat mata |
| Pita pembatas bergeser | `.ribbon` | `6.8s` `cubic-bezier(.37,0,.63,1)` | `translateY` maksimal `5px` dan rotasi `0.8deg` |
| Pendar pastel di belakang judul | `.hush` | `9s` `cubic-bezier(.37,0,.63,1)` | opasitas `0.5` sampai `0.88`, amplitudonya paling rendah di antara semua gerak |
| Paket data berjalan | `.pkt` | `5.4s` `cubic-bezier(.4,0,.6,1)` | `translateY` menempuh lajur udara antar kartu, jarak tertulis di keyframe (`laneRun`), dua paket mengejar per lajur dengan jeda berbeda |
| Cincin kedatangan | `.ring` | `3.4s` `cubic-bezier(.22,.61,.36,1)` | `scale(.55)` ke `scale(1.7)` lalu hilang, radius `6px` sampai `9px`, selalu di lajur udara |
| Garis putus-putus jalur balik | `.trace` | `2.8s` linear | `stroke-dashoffset` bergerak `-28px` |
| Kilau melintas garis bawah judul | `.gleam` | `11s` `cubic-bezier(.4,0,.2,1)` | dash pendek `20 300` menyapu `-140px` lalu istirahat, opasitas `0` di luar sapuan |
| Kilau pulang di rel balik | `.glint` | `9s` `cubic-bezier(.4,0,.2,1)` | dash `24 900` menempuh `-880px` menyusuri jalur field kembali ke kalimat |
| Titik tinta berkedip | `.twinkle` / `.twinkle-b` / `.twinkle-c` | `5.8s`, `7.2s`, `8.6s` | `scale` `0.85` ke `1.18` dan opasitas `0.18` ke `0.95`, jeda `-2.4s` dan `-4.8s` |
| Cincin gema di pita | `.rip` | `4.6s` hero, `5.4s` divider | `scale(.5)` ke `scale(1.5)` lalu hilang, radius dasar `10px` supaya tetap di dalam kanvas |
| Lampu simpul berdenyut | `.pulse` | `4.6s` ease-in-out | `scale(.8)` ke `1.25` dan opasitas `0.22` ke `0.95`, jeda turun `-0.38s` per simpul |
| Tepi simpul fokus bernapas | `.rim` | `5.2s` `cubic-bezier(.37,0,.63,1)` | `stroke-opacity` `0.55` sampai `1` pada `desktop-ui` dan `worker` |
| Kartu tahap muncul dari bawah | `.rise` | `0.9s` `cubic-bezier(.22,.61,.36,1)` sekali jalan | `translateY(10px)` ke nol dan opasitas `0` ke `1`, jeda `0.12s` per kartu, bingkai diamnya posisi akhir |
| Lampu menuruni nomor tahap | `.walk` | `8s` `cubic-bezier(.4,0,.2,1)` | garis vertikal `x=48` berjalan dari `y=120` ke `y=664`, melintasi nomor `01` sampai `05` |
| Wajik pembatas berayun | `.dia` | `9.6s` `cubic-bezier(.37,0,.63,1)` | `rotate(-7deg)` ke `rotate(7deg)` dan `scale(.94)` ke `1.06` |
| Sudut folio bernapas | `.corner` | `8.5s` `cubic-bezier(.37,0,.63,1)` | dua busur sudut di hero, `opacity` `0.26` sampai `0.85`, jeda `-3.4s` |
| Pendar kedua di hero | `.aura` | `13s` `cubic-bezier(.37,0,.63,1)` | gradien radial panel di sudut kanan atas, `opacity` `0.34` sampai `0.72`, periode paling lambat di seluruh suite |
| Pendar pelan di tepi simpul fokus | `.beam` | `5.2s` `cubic-bezier(.37,0,.63,1)` | rect gradien di belakang `desktop-ui` dan `worker`, `opacity` `0.035` sampai `0.1`, niat utamanya menggenapkan `.rim` |
| Pendar ochre di sudut kiri bawah hero | `.glow` | `10.4s` `cubic-bezier(.37,0,.63,1)` | gradien radial ochre, `opacity` `0.18` sampai `0.42`, jeda `-4.6s`, mengimbangi `.aura` di sudut kanan atas |
| Garis putus-putus lajur tahap | `.track` | `3.2s` linear | `stroke-dashoffset` `-24px`, garis `x=75` dari `y=108` ke `y=700`, jatuh di kolom nomor |
| Lingkar nomor tahap bernapas | `.chip` | `5.2s` `cubic-bezier(.37,0,.63,1)` | `scale(1)` ke `scale(1.07)` dan `opacity` `0.12` ke `0.3`, jeda `-1.3s`, radius `18px` di seputar nomor |
| Wajik sayap berayun | `.dia-b` | `8.2s` `cubic-bezier(.37,0,.63,1)` | dua wajik kecil di ujung rambut divider, `rotate(6deg)` ke `rotate(-6deg)` dan `scale(.9)` ke `1.05`, jeda `-2.1s` |
| Kilau pita dividen | `.spark` / `.spark-b` | `6.4s` `cubic-bezier(.4,0,.2,1)` | dash `14 400` menyapu `-270px` menyusuri rambut kiri dan kanan, jeda `-3.2s` |

Aturan mesin yang wajib dipenuhi setiap berkas beranimasi.

- `transform-box: fill-box` dan `transform-origin` eksplisit pada setiap kelas yang memakai
  `transform`. Tanpa itu, Safari 15.4 ke bawah menggambar animasi di tempat yang salah.
- Setiap simpul yang dianimasikan dibungkus `<g>` statis. Jangan menaruh animasi pada induk
  yang sama dengan transformasi tata letak.
- Jeda antar elemen tidak boleh seragam. Animasi yang bergerak bersamaan persis terlihat seperti
  template, bukan seperti benda yang hidup.
- **Setiap teks wajib diukur sebelum digambar.** Lebar dihitung dengan tabel metrik DejaVu
  (sans, mono, bold) lalu dibandingkan dengan lebar kotak yang tersedia. Kalau tidak muat, aset
  tidak boleh dibangun sama sekali. Angka bulat hasil kira-kira adalah akar dari tumpang tindih,
  jadi jangan pernah menaruh label tanpa mengukur lebih dulu.
- **Batas aman konten** adalah `x=40` sampai `x=600` pada kanvas `640px`. Tidak ada teks atau ikon
  yang boleh melewati batas itu, dan jarak teks ke tepi kanvas minimal `18px` di kiri serta kanan.
- **Padding kartu minimal `18px`** di kiri dan kanan, `20px` bila kartu berikon di kanan. Ikon
  kanan berukuran `24 x 24` pada skala `1.25` menempati `30px`, jadi teks berhenti `56px` sebelum
  tepi kanan kartu. Kalau teks tidak muat, perkecil kalimatnya atau pendekkan nama berkasnya,
  jangan menggeser ikon ke atas teks.
- **Jarak antar baris kartu minimal `40px`** dan panjang garis panah di lajur itu `32px` supaya
  mata masih melihat arahnya pada lebar `340px`. Cincin dan paket hanya duduk di lajur kosong itu.
- **Tinggi kartu simpul `76px`**, dua baris teks duduk di `y+35` dan `y+58`, ikon kanan di tengah
  tinggi kartu. Kartu lebar penuh pada arch dan flow memakai `rx=16` sampai `rx=20`.
- **Tidak ada lajur kosong lebih dari `40px`** di antara blok. Kalau sebuah blok terpisah jauh,
  isi dengan label, garis rambut, atau pendar, bukan dibiarkan menganga.
- Tidak ada garis rambut yang boleh menembus teks. Garis latar diletakkan di luar kotak teks,
  bukan di belakangnya, kecuali memang menjadi penggaris folio yang sengaja di belakang baris
  dan berhenti sebelum tepi kartu.
- Anggaran gerak per kartu maksimal 34 elemen beranimasi. Hitungan sekarang, hero 25, arch 34,
  flow 31, divider 13, vox 24, vault 8. Kalau mau menambah, kurangi dulu yang lain supaya tidak
  jadi hingar.
- Keluarga warna hanya dipakai sebagai warna teks bila keluarga itu lolos 4,5:1 di atas latarnya.
  Pine, rose, ochre, dan mist v1.7 semuanya lolos di Light, dan tint kartu beropasitas `0.14`
  menjaga judul tetap di atas 4,3:1. Satu kartu memakai satu keluarga saja sebagai warna judul,
  ikon, dan tint, dan keluarga yang sama dipakai konsisten untuk watak yang sama di semua aset.
- Ikon monoline wajib digambar di dalam berkas sebagai `<path>`, `<circle>`, `<ellipse>`, atau
  `<rect>` tanpa `fill`, dengan `stroke-linecap` dan `stroke-linejoin` bulat. Ikon tidak pernah
  menggantikan tinta untuk isi kalimat; ia hanya duduk di samping judul atau di dalam kartu.
  Kotak ikon wajib punya ruang kosong minimal `10px` dari teks dan dari tepi kartu.
- Teks di dalam berkas tidak boleh memakai tanda kurung sudut mentah (`<` atau `>`), karena akan
  dibaca sebagai awal tag dan merusak XML. Tulis `tahun` atau `&lt;tahun&gt;` bila perlu.
- Lapisan warna di belakang isi kartu selalu berupa rect `<rect>` pastel beropasitas `0.16` dengan
  radius sama seperti kartunya, digambar setelah panel dan sebelum teks. Opasitas panel kartu
  dinaikkan ke `0.94` supaya tint tetap terlihat, dan di level itu kontras tinta di atas tint
  terendah masih 9,1:1.
- Setiap kelas yang menganimasikan `opacity` atau `scale` wajib menulis nilai dasarnya di aturan
  kelas itu (`opacity: .06`, `opacity: .5`), bukan hanya di dalam `@keyframes`. Bingkai diam yang
  dirender tanpa animasi, atau renderer yang mengabaikan keyframes, akan menggambar nilai dasarnya,
  dan tanpa itu pendar `.beam` tampil sebagai blok pekat.
- Dekorasi tidak boleh menabrak teks, nomor tahap, atau tepi kartu. Garis berjalan `.walk` di flow
  tinggal di margin kanan `x=624` di luar kartu, `.track` di kolom nomor `x=75`. Cincin dan lampu
  tidak pernah diletakkan di atas huruf.
- Periode looping minimal `2.8s` (kecuali langkah `stroke-dashoffset` pada `.trace`), maksimal
  `11s`. Tidak boleh ada gerak yang lebih cepat dari itu, dan tidak boleh ada dua kelompok yang
  berdetak dengan periode sama di satu wilayah pandang.
- Kelas yang bergantung pada sapuan dash (`.gleam`, `.glint`, `.walk`) wajib memakai
  `stroke-dasharray` dan menulis `stroke-dashoffset` di dalam keyframe, bukan lewat `var()`.
- Kecerahan teks tidak boleh ikut berdenyut. Yang boleh berkedip hanya benda kecil
  (`r <= 3.5px`), cincin, kilau, dan tepi kartu.
- Blok `@media (prefers-reduced-motion: reduce)` wajib ada dan mematikan seluruh animasi tanpa
  menghilangkan isi. Gambar diam harus tetap menyampaikan hal yang sama.
- Bingkai diam harus layak dibaca. Semua teks minimal `11px` pada kanvas `960px`, kontras teks
  minimal 4.5:1 terhadap latar, dan tidak ada label yang menempel di tepi atau tertimpa bentuk lain.
- Ukuran berkas maksimal `80 KB`, target sehat di bawah `45 KB`. Setiap aset punya pasangan
  `-light.svg` dan `-dark.svg` yang strukturnya identik dan hanya berbeda nilai warna.
- `role="img"` dan `aria-labelledby` wajib, begitu pula `<title>` dan `<desc>` yang menjelaskan
  isi gambar dengan kalimat utuh. Keduanya juga prosedur kesetaraan akses, bukan hiasan.
- Jarak gerak ditulis sebagai angka di dalam `@keyframes` (`runA`, `runB`, `beadA`, `ringSm`).
  Jangan memakai `var(--run)` atau variabel CSS lain: nilai custom property di dalam animasi tidak
  konsisten pada setiap renderer. Stagger cukup lewat `animation-delay` eksplisit per elemen.
- Paket dan cincin bergerak di lajur yang kosong. Jarak tempuhnya harus berhenti sebelum kotak
  berikutnya, dan cincin hanya ditaruh di tengah ruang kosong antar node. Kalau lajur terlalu
  sempit untuk cincin, kecilkan cincinnya, jangan geser garis.
- Keadaan dasar setiap elemen adalah bingkai akhir yang lengkap. `prefers-reduced-motion` boleh
  mematikan gerak, tetapi tidak boleh mengubah susunan, dan hanya paket serta cincin yang
  disembunyikan karena bingkai diamnya memang tidak memuat mereka.
- Ukuran huruf terkecil di dalam SVG `14px` pada kanvas `640px` (nama node `19px`, sublabel
  `14px` sampai `14.5px`, label zona `14px` mono kapital). Pada kolom ponsel ~340px huruf `14px`
  masih tergambar sekitar `7,4px`, jadi jangan turun ke `13px` demi memaksa label masuk kotak;
  perpendek labelnya atau potong kartunya jadi dua baris.
- Setiap kartu simpul memakai `rx=16` dan `fill` panel, bukan latar transparan, supaya kabel dan
  paket tidak pernah terlihat menembus. Konektor ortogonal wajib punya lajur udara minimal `40px`
  di antara dua kartu; paket bergerak `22px` dan cincin berjari-jari `9px` hanya hidup di lajur
  itu. Tidak ada cincin yang ditempatkan di atas badan kartu atau di atas teks.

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
- Batas yang diakui berubah, termasuk status `needs-manual-uat` yang sudah benar-benar diuji manual
  atau fitur `planned` yang akhirnya dikirim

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
3. Dilarang keras: screenshot, video/GIF embed, dinding badge pelangi (maksimal 5 badge `flat-square`),
   spam emoji, klaim tanpa bukti di kode/CI, dan kata-kata marketing kosong.
4. Penulisan mengikuti anti-slop: kalimat langsung dengan subjek manusia, fakta spesifik,
   variasi panjang kalimat, hindari em dash dan kontras formulaic "bukan X, melainkan Y".
5. Token desain SVG wajib mengikuti palet empat keluarga pastel v1.7 di atas (Light `#FBF7F2` /
   `#3A6C5E`, rose `#A85563`, ochre `#8F6326`, mist `#4E7093`, Dark `#1B2023` / `#9ACFB9`, rose
   `#D9A0A7`, ochre `#E0B77F`, mist `#A3BEDC`). Jangan karang palet baru, dan jangan kembali ke
   palet gelap pekat atau gradien pelangi.
6. Setelah edit, jalankan pemeriksaan yang sama dengan workflow
   `.github/workflows/readme-guard.yml`: XML SVG valid, tanpa `<script>`/`on*=`/SMIL,
   `prefers-reduced-motion` ada pada SVG beranimasi, ukuran SVG maksimal 80 KB,
   semua path relatif di README ada di repo, dan tidak ada embed `.mp4/.mov/.webm/.gif`.
7. Lapisan pengingat CI bersifat advisory saja. Keputusan akhir tetap di penulis PR
   lewat catatan `README: Updated (...)` atau `README: N/A (...)`.

## Pemeriksaan gambar sebelum menutup PR

Alat render tidak selalu tersedia di sandbox. Kalau `rsvg-convert`, `inkscape`, dan `cairosvg`
tidak ada, gambar tetap bisa diperiksa lewat `@resvg/resvg-js` di Node, dipasang di luar repo
(misalnya `/tmp/svgtool`) supaya tidak menambah berkas ke pohon Git. Untuk mengukur teks, pasang
`opentype.js` dan `pngjs` di folder yang sama, lalu jalankan pemeriksaan otomatis sebelum melihat
gambar. Pemeriksaan itu wajib menguji lima hal, yaitu teks menabrak teks, teks menembus tepi
kotak, ikon menabrak atau terlalu dekat ke teks, garis lurus menembus teks, dan padding kotak
di bawah `6px`. Setelah nol temuan, render semua pasangan `-dark.svg` dan `-light.svg` pada lebar
`640px` dan `340px`, lalu periksa dengan mata untuk enam hal ini.

1. Tidak ada teks yang terpotong kotak atau menempel garis.
2. Tidak ada garis yang menembus node, dan tidak ada dua label yang bertumpuk.
3. Setiap konektor punya arah yang terbaca dan jarak yang sama di kedua ujungnya.
4. Cincin dan paket berada di ruang kosong, bukan di atas label atau garis node.
5. Pasangan Light dan Dark sama-sama enak dibaca, tidak ada teks yang tenggelam ke latar.
   Ikon tidak menyentuh huruf, dan setiap ikon masih terbaca bentuknya pada lebar `340px`.
6. Pada bingkai diam, benda bergerak yang tersembunyi (`pkt`, `ring`, `glint`, `gleam`, `rip`,
   `walk`) tidak menyisakan bekas, dan lampu `.pulse` masih terbaca sebagai titik redup.

Pemeriksaan gerak (frame tengah animasi) hanya bisa dipercaya kalau dirender di peramban asli.
Kalau itu belum dilakukan, tulis terus terang di ringkasan PR.

## Perintah pemeriksaan cepat sebelum push

Tiga baris di bawah cukup untuk menangkap hampir semua pelanggaran suara. Jalankan dari akar repo.

```bash
# 1. Kata ganti orang pertama tunggal di README (harus nol keluaran)
grep -nEi '\b(aku|akulah|akupun|diriku)\b' README.md

# 2. Kata ganti yang sama di dalam teks SVG (harus nol keluaran)
grep -nEi '<text[^>]*>[^<]*\b(aku|akulah|akupun|diriku)\b' .github/assets/*.svg

# 3. Titik dua di luar blok kode, tabel, dan URL (butuh grep -P, biasanya nol)
grep -nP '^(?!\s*(\||>|```|#|\$|<!--))[^:`]*: [^/]' README.md | grep -v 'http'
```

## Protect-list seam

Saat mengedit prosa, strip hanya kebiasaan mesin: kata buzzword, klise gombal AI Indonesia,
kalke "yang mana"/"di mana", konektor birokratis, em dash berlebihan, CTA formulaic.
JANGAN ratakan suara intimnya: sapaan `kamu`, ritme tidak rata, metafora domain di bawah,
dan kalimat pendek yang jatuh pelan adalah bagian dari suara repo ini dan dilindungi.

### DO / DON'T suara repo ini

- DO: "Field itu ikut berpindah saat dokumenmu disalin ke laptop lain, karena data sitasi tinggal di dalam fieldnya sendiri."
- DON'T: "SitasiRS menghadirkan pengalaman sitasi tanpa batas di era digital." (gombal generik, gagal uji tukar nama)
- DO: "Pukul sebelas lewat, draf masih separuh jalan. Kursor berkedip sendirian, menunggu seseorang yang mulai lupa sumbernya sendiri."
- DO: "Ia bagian dari dokumen, ikut berpindah saat naskah disalin ke laptop lain, dan masih bisa dibaca Word bertahun kemudian, seperti surat kecil yang tetap terlipat rapi di dalam amplopnya." (simile membumi, tumbuh dari field asli di dalam dokumen)
- DON'T: "Selanjutnya, perlu dicatat bahwa SitasiRS merupakan sebuah solusi pengelolaan referensi yang mana hal ini memungkinkan kamu untuk..." (kalke birokratis/penerjemah)
- DO: "Lebih baik mendengarnya dari aplikasi sendiri daripada dari penguji sidang."
- DON'T: seruan penyemangat yang memakai kata ganti orang pertama ditambah klise dan tiga tanda seru (dua pelanggaran sekaligus)

## Metafora inti (berakar di fitur nyata repo ini)

1. Field sitasi asli tinggal di tengah kalimat dan ikut berpindah bersama dokumen
   (`wdFieldAddin = 81`, Traveling Library, `ADDIN CSL_CITATION`).
2. Semua ingatan tinggal di folder `data/` di samping `.exe`, bisa dibawa pulang,
   tidak menitip ke server asing (mode portabel, SQLite lokal, tanpa telemetri).
3. Setiap perubahan Word dibungkus `UndoRecord`: ketikan yang keliru selalu bisa ditarik kembali.
4. `Alt+M` bersikap sopan: hanya menyala saat `WINWORD.EXE` di depan, diam untuk aplikasi lain.
5. Lencana retraksi berkata pelan bahwa artikel yang dipegang sudah ditarik penerbitnya.
6. Auditor menyusuri `.docx` dan menghitung field sitasi yang masih hidup, tanpa mengubah apa pun.
7. Dua jalur masuk ke satu mulut `worker` di lantai bawah, satu thread latar yang menyimpan dengan
   sabar dan tidak pernah mengeluh soal jam berapa sekarang (worker tunggal, satu transaksi per
   baris, indeks FTS5 diperbarui di transaksi yang sama).
