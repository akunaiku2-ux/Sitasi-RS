---
name: repo-readme
description: "Wajib dievaluasi setiap agen SELESAI mengerjakan tugas/PR di SitasiRS. Menentukan apakah README.md (dan diagram .github/assets/*.svg bila arsitektur berubah) harus diperbarui pada commit/PR yang sama, atau dilewati dengan alasan README: N/A. Gunakan sebelum menutup tugas apa pun di repo ini."
license: MIT
metadata:
  version: "2.6"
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

- **Layout Archetype (v2.6):** A. Ngajak ngobrol. README dibuka seperti orang nyapa kawannya di
  kedai, bukan dengan perkenalan produk. Kalimat pertama harus berupa ajakan atau sapaan, dan yang
  paling dianjurkan persis gaya ini: `Woi bujang, cak lah ko tengok ini.` Setelah itu langsung
  masuk ke keluhan yang sama-sama pernah dialami pembaca. Dilarang membuka dengan `SitasiRS` sebagai
  subjek, dilarang membuka dengan kalimat yang menjelaskan isi aplikasi, dan dilarang membuka dengan
  data teknis. Urutan yang benar: sapaan, keluhan, pengalaman pribadi singkat, baru cara pakenya.
  Dilarang memulai README dengan memperkenalkan aplikasinya, dilarang menyebut nama aplikasi di
  kalimat pembuka, dan dilarang menulis paragraf bernada promosi seperti `SitasiRS adalah solusi
  untuk...` atau `SitasiRS hadir untuk membantu...`. Nama aplikasi baru boleh muncul setelah
  obrolannya jalan. Judul bagian juga ditulis lisan, bukan lisan-teknis: `Gimana cara kerjanya`,
  `Yang bisa dipake`, `Angkanya ini`, `Yang belum beres`, `Cara pakenya`, `Mau bangun sendiri`,
  `Lisensinya`. Kalau judul bagian diganti, TOC di atas wajib ikut disinkronkan supaya jangkar
  `#heading` tetap hidup. Fakta rinci tetap di tabel, prosa cuma jadi obrolannya.
- **SVG Visual Motif (v2.0):** garis folio (ruling notebook), pita pembatas buku (bookmark ribbon),
  kurung field sitasi `ADDIN CSL_CITATION` yang bernapas, dan kini lima keluarga pastel. Setiap aset
  punya komposisi dan kosakata gerak sendiri, tidak ada dua aset yang berbagi kerangka. Motif itu
  dibawa oleh set ikon monoline `24 x 24` yang digambar sendiri di dalam `<style>` yang sama, dengan
  `stroke-linecap` dan `stroke-linejoin` bulat, tebal `1.7` sampai `2.0`, tanpa `fill`, dan tanpa
  rujukan ke luar repositori. Kosakata ikonnya terkunci, yaitu `doc`, `clipboard`,
  `archive`, `search`, `book`, `lock`, `shield`, `glasses`, `alert`, `bolt`, `quill`, `ribbon`,
  `folder`, `db`, `eye`, `brackets`, `calendar`, dan `package`. Ikon selalu mewakili benda nyata di
  repo ini, misalnya `brackets` untuk field sitasi, `db` untuk SQLite, `eye` untuk pratinjau PDF,
  `lock` untuk `config.toml` dan `instance.lock`, `package` untuk arsip portabel. Jangan kembali ke
  banner kotak generik dengan titik-titik dekoratif, gradien pelangi, ilustrasi stok, atau emoji.
- **Bentuk poster (v2.0):** semua aset berkanvas `520px` supaya tulisan benar-benar terbaca di ponsel.
  Enam pasang aset, yaitu hero `520 x 544`, arch `520 x 994`, flow `520 x 836`, divider `520 x 32`,
  vox `520 x 780`, dan vault `520 x 848`. Margin kiri dan kanan `28px`, jadi seluruh konten duduk di
  dalam `x=28` sampai `x=492` dan lebar kolom isi `464px`. Kanvas `520px` adalah keputusan sadar,
  bukan angka bebas: pada kolom ponsel selebar ~340px gambar menyusut ke 0,654x, jadi satu huruf
  `15px` masih tergambar sekitar `9,8px` dan judul `30px` masih `19,6px`. Jangan kembali ke kanvas
  `640px` atau `960px` hanya karena terasa lebih lega di laptop, karena labelnya kembali jadi tekstur
  di ponsel. Tata letak vertikal, kartu penuh atau dua kolom maksimal, dan rapat ke bawah. Di README,
  kartu dilampirkan dengan `width="520"` supaya di laptop tidak melar melebihi ukuran aslinya,
  sementara di ponsel ia mengisi kolom. Tinggi tiap aset tumbuh mengikuti tumpukan barisnya, bukan
  angka bulat yang ditebak, dan generatore wajib gagal kalau baris terakhir melewati batas bawah.
- **Palet aset README (v2.0, lima keluarga pastel):** delapan warna hex per berkas, sisanya lahir
  dari opacity dan tumpukan bentuk, bukan hex baru. Tiga netral, satu tinta, dan sampai empat dari
  lima keluarga warna yang semuanya cukup gelap untuk teks. Light kanvas `#FBF7F2`, panel `#FFFFFF`,
  garis rambut `#E4DCD2`, tinta `#2F3634`, pine `#35695B`, rose `#A05060`, ochre `#875D21`, mist
  `#4A6B8E`, plum `#6E5591`. Dark kanvas `#1B2023`, panel `#232B2D`, garis rambut `#364043`, tinta
  `#E7EDEA`, pine `#9ACFB9`, rose `#D9A0A7`, ochre `#E0B77F`, mist `#A3BEDC`, plum `#C3B2E3`. Kontras
  tiap keluarga di Light terhadap kanvas, pine 5,9:1, rose 5,2:1, ochre 5,4:1, mist 5,2:1, plum
  5,8:1, dan tinta 11,6:1 di Light serta 13,9:1 di Dark. Di Dark kelimanya di atas 7,4:1. Karena
  kelimanya lolos 4,5:1, teks berwarna keluarga diizinkan, tetapi tetap dengan disiplin. Satu kartu
  hanya memakai satu keluarga sebagai warna judul, ikon, dan tintnya, dan tint itu beropasitas
  `0.14` sehingga kontras judul di atas tintnya sendiri masih di atas 4,5:1 di Light dan 5,0:1 di
  Dark. Karena delapan hex sudah terpakai oleh kanvas, panel, garis rambut, tinta, dan empat
  keluarga, satu aset memilih empat keluarga saja dan melepas satu. Tidak ada warna neon atau
  gradien pelangi, dan gradien hanya boleh berupa pendar radial lembut atau sapuan linear satu
  keluarga dari pekat ke transparan, bukan pelangi ungu kebiruan. Palet aplikasi di
  `crates/desktop-ui/src/theme.rs` tidak diubah; palet ini hanya untuk aset `.github/assets/*.svg`.
  Kekayaan warna datang dari empat lapis. Pertama, tint panel beropasitas `0.14` di belakang isi
  kartu. Kedua, tiap keluarga punya watak sendiri yang dipegang konsisten di seluruh aset, pine
  untuk mesin dan penyimpanan, mist untuk jalur sitasi dan lapisan baca, ochre untuk jalur pustaka
  dan keluaran, rose untuk jalur balik dan penanda peringatan, plum untuk jembatan Word dan naskah.
  Ketiga, konektor, penanda panah, simpul, dan cincin memakai warna keluarga jalurnya. Keempat, dua
  pendar radial pastel lembut di kanvas, dan satu di antaranya bergerak pelan.
- **Bingkai dan pendar (v2.1):** bingkai luar wajib satu rambut `@HAIR@` ditambah satu tanda aksen
  pendek di tengah tepi atas, bukan gradien keliling berwarna-warni. Gradien dua keluarga di
  sekeliling sudut terbaca seperti noda, bukan seperti garis. Pendar latar dibatasi dua per aset,
  pusat `0,50` paling tinggi, dan opasitas puncak turun dari `0,8` ke `0,5` supaya tidak terlihat
  seperti coretan kuas di balik tulisan. Gradien hanya boleh muncul sebagai pendar radial itu dan
  sebagai sapuan linear satu keluarga untuk pita pembatas.
- **Voice Persona (v2.4):** kawan ngobrol Medan yang blak-blakan, tengil, dan santai, tapi paham
  isi repo. Blak-blakan 0.5 / tengil 0.3 / santai 0.2. Kalimatnya diucapkan, bukan ditulis. Yang
  penting, pola kalimatnya juga lisan, bukan cuma kosakatanya.

  **Tabel juga diobrolin (v2.6).** Isi sel tabel bukan cuma fakta, nada bicaranya juga lisan. Kolom
  kiri tetap boleh singkat, tapi kolom kanan ditulis seperti orang ngomong, contohnya `Nulisnya
  atomik, lewat berkas .tmp baru rename` atau `Dibikin sendiri di sampingnya, soalnya
  PORTABLE_MODE.txt aktif`. Yang tidak boleh berubah di dalam tabel hanya angka, nama perintah, nama
  berkas, nama field, dan status. Judul kolom juga lisan, misalnya `Bisa apa` dan `Sampai mana`.
  Jangan biarkan tabel terasa seperti dokumentasi resmi di tengah README yang ngobrol.

  **Boleh sebut pengalaman pribadi (v2.6).** Penulis boleh ngaku pernah kena masalahnya sendiri,
  misalnya `Awak pun pernah gitu, makanya awak bikin ini`. Ini yang bikin nadanya jadi obrolan, bukan
  brosur. Tapi jangan sampai jadi promosi: cukup akui masalahnya, jangan muji aplikasinya sendiri.

  **Dilarang promosi (v2.5, mutlak).** Prosa tidak boleh menjual. Tidak ada pujian ke diri sendiri,
  tidak ada `solusi`, `membantu`, `memudahkan`, `canggih`, `praktis`, `modern`, `powerful`, tidak ada
  perkenalan fitur yang berbunyi seperti brosur. Kalau sebuah kalimat bisa dipindah ke halaman
  penjualan tanpa ada yang aneh, kalimat itu salah. Yang benar adalah ngobrol: sebut masalahnya,
  sebut apa yang aplikasi ini lakukan soal masalah itu, lalu berhenti. Sapaan `ko` dan `kau` dipakai
  selang-seling. `awak` maksimal sekali dalam satu berkas, dan hanya di kalimat yang memang
  bercerita tentang diri.

  **Jangan jadi buku manual (v2.4, mutlak).** Ini kesalahan yang paling sering lolos. Menjelaskan
  isi aplikasi dengan rapi justru bikin nadanya balik formal, walaupun kosakatanya sudah Medan.
  Aturannya: prosa tidak boleh mendaftar fitur, tidak boleh menjelaskan cara kerja komponen satu
  per satu, tidak boleh mendefinisikan istilah, dan tidak boleh menyimpulkan ulang isi kalimat
  sebelumnya. Obrolan yang benar itu bilang barangnya buat apa, buat siapa, dan enaknya gimana,
  lalu berhenti. Rincian crate, tabel, flag, dan angka tetap di tabel dan di blok kode, bukan
  diramu jadi paragraf. Kalau sebuah paragraf bisa dipindah ke tabel tanpa kehilangan apa pun,
  paragraf itu harusnya bukan prosa.

  **Cara ngobrolnya, bukan cara nerangin (v2.4).** Bandingkan. Nerangin: `SitasiRS menyediakan
  antarmuka desktop dengan tema Terang, Gelap, dan Kertas Sepia`. Ngobrol: `Temanya ada tiga, ada
  yang gelap buat begadang.` Nerangin: `Aplikasi menyimpan data secara lokal dalam basis data
  SQLite`. Ngobrol: `Datanya di laptop sendiri, nggak ada yang ngumpulin.` Kalimat obrolan selalu
  punya orang di dalamnya, entah pembacanya atau yang ngomong, dan hampir selalu lebih pendek.

  **Larangan lapis sastra (v2.3, mutlak).** Prosa README dan `<text>` SVG wajib bersih dari:
  `puitis`, `kesastraan`, `majas`, `metafora indah`, `simile` atau perumpamaan apa pun, `personifikasi`,
  `diksi pilihan`, `irama`, `rima`, `kata mutiara`, `kalimat pembuka yang menghakimi perasaan`,
  `kalimat penutup yang menggantung manis`, `bait`, `larik`, `cerita`, `babak`, `suasana`, `haru`,
  `rindu`, `senja`, `malam yang panjang`, `bintang`, `bulan`, `angin`, `kopi`, `hujan` sebagai hiasan,
  atau apa saja yang berbunyi seperti puisi, novel, caption galau, atau caption motivasi. Larangan ini
  berlaku di semua bagian, termasuk alert, caption gambar, alt, dan teks di dalam SVG.

  **Larangan prosa kaku (v2.3, mutlak).** Selain larangan itu, prosa wajib dipecah dari pola baku.
  Yang dilarang: kalimat majemuk panjang bertingkat dengan `yang`, `sehingga`, `agar`, `meskipun`,
  `sedangkan`, `adapun`, `sebagaimana`, `berdasarkan`; pembuka bernada laporan seperti `perlu
  dicatat`, `dapat disimpulkan`, `hal ini`, `berkenaan dengan`, `dalam rangka`; enumerasi berimbang
  `pertama`, `kedua`, `ketiga`; definisi berpasangan `adalah ketika`, `merupakan`; dan kalimat
  penjelas yang mendefinisikan diri sendiri lalu diringkas lagi di kalimat berikutnya.

  **Cara menulis yang benar.** Satu kalimat satu pikiran, paling sering di bawah 14 kata. Pecah
  kalimat panjang jadi dua atau tiga, campur yang pendek dan yang agak panjang, dan mulai kalimat
  dengan kata sambung lisan (`terus`, `habis itu`, `makanya`, `soalnya`, `jadi`, `kalau`, `tapi`).
  Boleh menggantung: `Gak ada akun. Gak ada server. Gak ada yang ngumpulin data.` Boleh satu kata
  berdiri sendiri sebagai kalimat pendek. Pertama orang boleh (`awak`, `ku`), kedua orang boleh
  (`kau`, `kelen`), dan `kita` boleh untuk mengajak. Pembaca diperlakukan seperti kawan yang duduk
  di sebelah, satu lawan satu, bukan seperti pembaca laporan.

  **Kamus rujukan.** Bentuk baku: `gak` dan `nggak` untuk `tidak`, `gausa` untuk `gak usah`, `udah`
  untuk `sudah`, `aja` untuk `saja`, `emang` untuk `memang`, `gitu` untuk `begitu`, `kek` untuk
  `seperti` dan `kayak`, `pala` untuk `terlalu` (`gak pala susah`, `jan pala formal`), `kali` untuk
  penguat (padanan `banget`), `cak` untuk `coba`, `tengok` untuk `lihat`, `cakap` untuk `ngomong`,
  `kekmana` dan `cemana` untuk `bagaimana`, `mo` untuk `mau`, `kelen` untuk `kalian`, `kedan` untuk
  `teman`, `litak` untuk `lelah`, `hajab` untuk `kacau`, `gerah` untuk `kesal`, `palak` untuk
  `sebel`, `sor` untuk `suka`, `angek` untuk `iri`, `getek` untuk `genit`, `mentiko` untuk `banyak
  tingkah`, `celit` untuk `pelit`, `recok` untuk `berisik`, `semak` untuk `berantakan`, `pacak`
  untuk `bisa` atau `mampu`, `kede` untuk `warung`, `pajak` untuk `pasar`, `kereta` untuk `motor`,
  dan `kocik`, `sikit` sebagai pengecil.
  Partikel yang biasa nempel di akhir: `lah`, `bah`, `kok`, `ye`, `pulak` (sedikit protes), `dulu`
  (perintah), `-nya` yang lisan (`tunggunya`, `mananya`). Sapaan yang paling sering dipakai orang
  Medan justru `ko`, bukan `kau`, jadi `ko` dan `kau` dua-duanya sah dan jangan diulang terus salah
  satu. Untuk orang pertama, pakai bentuk singkat yang nempel di kata kerja, yaitu awalan `ku-`
  (`kubilang`, `kulihat`) atau akhiran `-ku` (`catatanku`), karena itu yang keluar kalau orang Medan
  ngomong cepat.

  **Struktur kalimat jangan rapi-rapi (v2.4).** Jangan menyusun tiga frasa sejajar dengan panjang
  mirip, jangan memakai pola `X, Y, dan Z` sebagai penjelas, dan jangan mengulang kerangka kalimat
  yang sama dua kali berurutan. Kalimat boleh rontok, boleh gantung, boleh balik, boleh ada kata
  yang sebenarnya bisa dibuang. Cukup satu ide per kalimat, habis itu titik. Kalau ada yang mau
  ditambah, mulai kalimat baru dengan `terus`, `soalnya`, `makanya`, `jadi`, atau `tapi`.

  **Ungkapan stok yang boleh dipakai, jangan semua sekaligus.** `aman lah`, `bujang lah`, `sikik
  aaaa`, `cemana`, `iyalah weh`, `tak usah ribet`, `gak usah`, `gas lah`, `sikat`, `selow`, `bentar
  dulu`, `apa pulak`, `kek gitu`, `jangan cemen`, `alamak`, `boleh tuh`, `betul kau`, `jangan-jangan`.
  Batasnya lima sampai delapan penanda dalam satu berkas. Lebih dari itu jadi kostum. Dan jangan
  pakai satu ungkapan di tiga bagian berbeda, karena itulah yang bikin bacanya putar-putar.

  **Sapaan jangan dipaksa (v2.6).** `ko` untuk yang diajak ngobrol, `kelen` untuk rame-rame,
  `ku-` atau `-ku` untuk cerita diri, `awak` boleh muncul dua sampai empat kali dalam satu berkas
  dan paling wajar dipakai di bagian pembuka waktu ngaku pernah kena masalahnya. Yang dilarang itu
  memaksanya di tiap kalimat, bukan memakainya. Sebagian besar kalimat tetap tanpa subjek, seperti
  orang ngobrol cepat.

  **Pilihan kata harus bervariasi.** Jangan mengulang satu kata kunci di lebih dari dua paragraf.
  Kalau `sitasi` sudah dipakai, giliran `referensi`, `rujukan`, `daftar pustaka`. Kalau `ribet`
  sudah dipakai, giliran `repot`, `pusing`, `litak`. Kalau `kelar` sudah dipakai, giliran `beres`,
  `udah`, `jalan`. Variasi ini wajib, bukan opsional.

### Aturan suara yang tidak bisa dinegosiasikan

1. **Kata ganti `aku` dilarang**, dalam bentuk apa pun, di prosa README maupun di dalam `<text>` SVG.
   Pola terlarang `(?<![\w-])(aku|akulah|akupun|diriku)(?![\w-])` harus berjumlah nol, tanpa
   pengecualian, termasuk di dalam kutipan dan tabel. Aturan ini sejak v2.2 sengaja dibiarkan sempit
   supaya tidak menangkap kata biasa seperti `pengakuan` atau `makmur`. Sejak v2.4 orang pertama
   ditulis dengan awalan `ku-` (`kubilang`, `kulihat`) atau akhiran `-ku` (`catatanku`, `punyaku`),
   dan `awak` boleh sesekali. Bentuk `aku` tetap nol, karena itu bukan bunyi Medan waktu ngobrol.
2. **Sapaan resmi repo ini `ko`, `kau`, `kelen`, dan `kita`.** `kamu` sudah tidak dipakai lagi dan
   harus berjumlah nol di README maupun di `<text>` SVG. `ko` dan `kau` untuk satu orang, `kelen`
   untuk sapaan jamak atau akrab, `kita` untuk mengajak. Ketiganya opsional, jangan dipaksa masuk ke
   tiap kalimat. Identitas teknis, nama crate, flag CLI, nama field Word, dan perintah tidak
   diterjemahkan. Sejak v2.4 pola kalimat juga wajib lisan, lihat butir 8 dan 9.
3. **Titik dua dilarang di prosa.** Berlaku untuk judul, paragraf, butir daftar, alert `> [!NOTE]`,
   caption, dan teks di dalam SVG. Yang dikecualikan hanya bagian mesin, yaitu URL, blok kode,
   YAML, izin berkas (`0600`, `dpapi:<hex>`), serta atribut CSS/XML.
4. **Nol emoji dekoratif.** Ikon vektor di aplikasi tidak pernah dipindahkan ke README.
5. **Nol klise.** Daftar larangan mencakup `tanpa batas`, `revolusioner`, `solusi terbaik`,
   `mudah digunakan`, `user-friendly`, `seamless`, `cutting-edge`, `game-changer`, `next-gen`,
   `ekosistem`, `sinergi`, `bukan sekadar aplikasi melainkan`, dan kalke `yang mana` atau `di mana`.
6. **Nol kata kotor, nol SARA, nol hinaan.** Tengil itu soal nada, bukan soal menyerang. Tidak ada
   umpatan, tidak ada hinaan fisik atau pribadi, tidak ada candaan yang menyerempet suku, agama,
   ras, atau golongan. Godaan yang boleh adalah godaan situasi, misalnya sidang, tenggat, atau
   lupa sumber sendiri.
7. **Nol em dash dan nol kontras formulaic.** Kontras `bukan X, melainkan Y` maupun `bukan X, tapi Y`
   yang dipakai berulang dilarang. Satu kontras blak-blakan sesekali boleh, selama yang dibandingkan
   benda nyata di repo ini.
8. **Nol gaya buku manual.** Prosa tidak boleh menjelaskan isi aplikasi fitur demi fitur, tidak
   boleh mendefinisikan istilah, dan tidak boleh menyimpulkan ulang kalimat sebelumnya. Kalau isi
   prosa bisa dipindah ke tabel tanpa kehilangan arti, berarti itu bukan prosa. Rinciannya ada di
   Voice Persona v2.4 di atas.
9. **Nol lapis sastra dan nol pola baku.** Prosa tidak boleh berbunyi seperti puisi, cerita, atau
   caption galau, dan tidak boleh memakai kerangka kalimat laporan. Rincian larangan dan cara
   menulis yang benar ada di Voice Persona v2.3 di atas. Ini pemeriksaan keras saat review, bukan
   saran.
10. **Nol klaim tanpa bukti.** Angka, status `implemented`, dan tautan run CI harus bisa diperiksa.
   Status yang hanya lolos mock tetap ditulis `needs-manual-uat` dan tidak pernah dinaikkan.

### Kontrak gerak untuk aset SVG

Animasi hanya boleh memakai satu blok `<style>` dengan CSS `@keyframes`. Tidak ada `<script>`,
`foreignObject`, atribut `on*`, SMIL (`<animate>`), webfont, maupun rujukan ke luar repositori.

Kosakata gerak v2.0 sengaja dipecah per aset. Tidak ada satu nama kelas atau satu nama keyframe
yang dipakai dua aset, supaya setiap poster punya watak geraknya sendiri dan tidak ada yang terasa
seperti salinan template. Tabel di bawah adalah daftar lengkapnya.

| Aset | Peran | Kelas | Durasi dan easing | Perilaku |
| --- | --- | --- | --- | --- |
| hero | Garis folio, margin, dan baris draf menggambar diri | `.draw` | `4.4s` `cubic-bezier(.22,.61,.36,1)` | `stroke-dashoffset` dari `1000` ke nol, sekali jalan, lalu diam |
| hero | Pendar pastel di belakang judul | `.hush` | `9s` `cubic-bezier(.37,0,.63,1)` | `opacity` `0.2` sampai `0.44` |
| hero | Kurung field sitasi bernapas | `.breathe` | `6.2s` `cubic-bezier(.37,0,.63,1)` | `opacity` `0.55` sampai `1`, `scale(1)` ke `scale(1.03)` |
| hero | Kilau melintas garis bawah judul | `.gleam` | `10.5s` `cubic-bezier(.4,0,.2,1)` | dash `26 240` menyapu `-120px`, `opacity` `0` di luar sapuan |
| hero | Manik cahaya menyusur baris kosong | `.bead` | `7.6s` `cubic-bezier(.37,0,.63,1)` | `translateX(-96px)` ke `translateX(96px)`, tetap di dalam kartu |
| hero | Titik tinta di margin kartu berkedip | `.twinkle` `/ .twinkle-b` `/ .twinkle-c` | `6.2s`, `7.8s`, `9.4s` ease-in-out | `scale(.86)` ke `scale(1.16)`, `opacity` `0.22` ke `0.95`, jeda `-2.6s` dan `-5.1s` |
| arch | Panah antar kartu menggambar diri | `.track` | `5.6s` `cubic-bezier(.24,.72,.3,1)` | `stroke-dashoffset` dari `900` ke nol, tiga panah dengan jeda `0.2s`, `0.5s`, `0.8s` |
| arch | Baris tabel meluncur masuk | `.lift` | `11s` linear | `translateX(0)` ke `translateX(212px)`, `opacity` `0` di kedua ujung |
| arch | Baris kedua menyusul | `.tip` | `13s` `cubic-bezier(.37,0,.63,1)` | `translateX(0)` ke `translateX(198px)`, periode berbeda supaya tidak seiring |
| arch | Tombol `Alt+M` berkedip sopan | `.blink` | `7.4s` `steps(1, end)` | `opacity` `0.28` ke `0.92`, hanya hidup separuh siklus |
| arch | Panah balik ke Word bernapas | `.shim` | `15s` `cubic-bezier(.37,0,.63,1)` | `opacity` `0.2` ke `0.8`, periode paling lambat di suite |
| arch | Panel digenapkan saat dilewati | `.hum` | `10.4s` `cubic-bezier(.37,0,.63,1)` | `opacity` `0.18` ke `0.5` pada tint jalur berkas dan rumah data |
| flow | Tulang belakang tangga menggambar diri | `.spine` | `5.8s` `cubic-bezier(.24,.72,.3,1)` | `stroke-dashoffset` dari `1200` ke nol, sekali jalan |
| flow | Tint kartu tahap menyala bergiliran | `.scan` sampai `.scan-e` | `12s` ease-in-out | `opacity` `0.1` ke `0.9`, jeda turun `-2.4s` per tahap, jadi lima kartu menyala seperti langkah berurutan |
| flow | Simpul tahap dipijat | `.mark` | `9.2s` `cubic-bezier(.37,0,.63,1)` | `scale(.88)` ke `scale(1.12)` pada titik `r=5,2px` |
| flow | Cabang retraksi menyusur | `.branch` | `6.4s` linear | `stroke-dashoffset` `30` ke `0` pada garis putus-putus `8 7` |
| flow | Lampu cabang retraksi menyala | `.beacon` | `10.8s` `steps(1, end)` | `opacity` `0.24` ke `0.95`, titik `r=4,4px` |
| vox | Tint kartu gaya masuk bergiliran | `.kind` sampai `.kind-d` | `7.6s` `cubic-bezier(.24,.72,.3,1)` | `opacity` `0.16` ke `1`, jeda `0.3s`, `0.6s`, `0.9s` |
| vox | Pita empat gaya menyala bergiliran | `.loom` | `9.8s` `cubic-bezier(.37,0,.63,1)` | `opacity` `0.22` ke `0.95`, jeda turun `-1.7s` per segmen pita |
| vox | Butir keluaran bergeser | `.sway` `/ .seesaw` | `11.6s` dan `12.4s` `cubic-bezier(.37,0,.63,1)` | `translateX` `9px`, arah berlawanan, tetap di dalam kartu |
| vox | Butir mesin menyusur puncak kartu | `.sweep` | `11s` `cubic-bezier(.37,0,.63,1)` | `translateX(0)` ke `translateX(372px)` dari `M+21` ke `W-M-21` |
| vault | Ubin isi folder masuk berurutan | `.shelf` | `9.4s` `cubic-bezier(.24,.72,.3,1)` | `translateX(9px)` ke nol dan `opacity` `0.2` ke `1`, jeda `-1.05s` per ubin |
| vault | Takik map dan jalur mode menyala | `.tabglow` | `10.6s` `cubic-bezier(.37,0,.63,1)` | `opacity` `0.22` ke `0.82` |
| vault | `instance.lock` bernapas | `.lockpulse` | `8.2s` `cubic-bezier(.37,0,.63,1)` | `scale(.94)` ke `scale(1.08)` pada lingkaran `r=9px` |
| vault | Jalur `%LOCALAPPDATA%` berdenyut | `.routebeat` | `12s` `cubic-bezier(.37,0,.63,1)` | `opacity` `0.28` ke `0.95` |
| vault | Titik `instance.lock` bergeser | `.slidewin` | `11.4s` `cubic-bezier(.37,0,.63,1)` | `translateX(46px)` lalu kembali, `opacity` `0.12` di ujung |
| divider | Pita pembatas masuk | `.ribbon` | `3.6s` `cubic-bezier(.24,.72,.3,1)` | `opacity` `0.1` ke `1`, sekali jalan |
| divider | Manik berjalan di pita kiri | `.drift` | `9.6s` `cubic-bezier(.37,0,.63,1)` | `translateX(0)` ke `translateX(116px)`, berhenti sebelum simpul tengah |
| divider | Wajik simpul folio berputar | `.glint` | `14s` `cubic-bezier(.37,0,.63,1)` | `scale(.86)` ke `scale(1.14)` dan `rotate(45deg)` |
| divider | Cincin simpul tengah bernapas | `.knot` | `8.4s` `cubic-bezier(.37,0,.63,1)` | `opacity` `0.34` ke `0.95` |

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
- **Batas aman konten** adalah `x=28` sampai `x=492` pada kanvas `520px`. Tidak ada teks atau ikon
  yang boleh melewati batas itu, dan jarak teks ke tepi kanvas minimal `14px` di kiri serta kanan.
- **Padding kartu minimal `14px`** di kiri dan kanan, `18px` bila kartu berikon di kanan. Ikon
  kanan berukuran `24 x 24` pada skala `1.0` menempati `24px`, jadi teks berhenti `42px` sebelum
  tepi kanan kartu. Kalau teks tidak muat, perkecil kalimatnya atau pendekkan nama berkasnya,
  jangan menggeser ikon ke atas teks.
- **Jarak antar kartu minimal `24px`** dan panjang panah di lajur itu `22px` supaya mata masih
  melihat arahnya pada lebar `340px`. Manik, baris meluncur, dan lampu hanya duduk di lajur kosong
  atau di dalam kartu yang memang disiapkan untuknya.
- **Tinggi kartu simpul `80px` sampai `96px`**, dua baris teks duduk di `y+32` dan `y+58`, ikon di
  kiri pada `x+16`. Kartu lebar penuh pada arch dan flow memakai `rx=16` sampai `rx=20`.
- **Tidak ada lajur kosong lebih dari `40px`** di antara blok. Kalau sebuah blok terpisah jauh,
  isi dengan label, garis rambut, atau pendar, bukan dibiarkan menganga.
- Tidak ada garis rambut yang boleh menembus teks. Garis latar diletakkan di luar kotak teks,
  bukan di belakangnya, kecuali memang menjadi penggaris folio yang sengaja di belakang baris
  dan berhenti sebelum tepi kartu.
- Anggaran gerak per aset maksimal 18 elemen beranimasi dan maksimal 8 keyframe. Hitungan
  sekarang, hero 15 elemen, arch 10, flow 13, divider 4, vox 17, vault 15, dengan 4 sampai 6
  keyframe per berkas. Angka ini turun jauh dibanding v1.8 yang memuat sampai 34 elemen, karena
  tujuannya aset yang ringan di ponsel. Kalau mau menambah, kurangi dulu yang lain supaya tidak
  jadi hingar.
- Keluarga warna hanya dipakai sebagai warna teks bila keluarga itu lolos 4,5:1 di atas latarnya.
  Pine, rose, ochre, mist, dan plum v2.0 semuanya lolos di Light, dan tint kartu beropasitas `0.14`
  menjaga judul tetap di atas 4,5:1. Satu kartu memakai satu keluarga saja sebagai warna judul,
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
- Dekorasi tidak boleh menabrak teks, nomor tahap, atau tepi kartu. Titik simpul di flow tinggal di
  tulang belakang `x=46` di luar kartu, panah di arch tinggal di `x=69` sejajar pusat ubin ikon,
  dan manik di hero bergerak di baris kosong `y=CY+146`. Lampu dan cincin tidak pernah diletakkan
  di atas huruf.
- Periode looping minimal `2.8s` (kecuali langkah `stroke-dashoffset` pada `.trace`), maksimal
  `11s`. Tidak boleh ada gerak yang lebih cepat dari itu, dan tidak boleh ada dua kelompok yang
  berdetak dengan periode sama di satu wilayah pandang.
- Kelas yang bergantung pada sapuan dash (`.gleam`, `.sweep`, `.branch`, `.track`, `.spine`) wajib memakai
  `stroke-dasharray` dan menulis `stroke-dashoffset` di dalam keyframe, bukan lewat `var()`.
- Kecerahan teks tidak boleh ikut berdenyut. Yang boleh berkedip hanya benda kecil
  (`r <= 3.5px`), cincin, kilau, dan tepi kartu.
- Blok `@media (prefers-reduced-motion: reduce)` wajib ada dan mematikan seluruh animasi tanpa
  menghilangkan isi. Gambar diam harus tetap menyampaikan hal yang sama.
- Bingkai diam harus layak dibaca. Semua teks minimal `14px` pada kanvas `520px`, kontras teks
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
- Ukuran huruf terkecil di dalam SVG `14px` pada kanvas `520px` (judul kartu `18px` sampai `20px`,
  isi kalimat `15px` sampai `16,5px`, sublabel `15,5px`, label zona dan eyebrow `14px` mono
  kapital). Pada kolom ponsel ~340px huruf `14px` tergambar sekitar `9,2px` dan huruf `15,5px`
  sekitar `10px`, jadi jangan turun ke `13px` demi memaksa label masuk kotak; perpendek labelnya
  atau potong kartunya jadi dua baris. Tulisan yang tidak muat harus menggagalkan generator lewat
  pengukuran, bukan lolos dengan huruf mengecil.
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
4. Penulisan mengikuti anti-slop: kalimat lisan yang dipecah pendek, fakta spesifik, variasi panjang kalimat,
   tanpa lapis sastra, tanpa em dash, dan tanpa kontras formulaic "bukan X, melainkan Y".
5. Token desain SVG wajib mengikuti palet lima keluarga pastel v2.0 di atas (Light `#FBF7F2` /
   `#35695B` pine, `#A05060` rose, `#875D21` ochre, `#4A6B8E` mist, `#6E5591` plum, Dark `#1B2023` /
   `#9ACFB9`, `#D9A0A7`, `#E0B77F`, `#A3BEDC`, `#C3B2E3`). Jangan karang palet baru, dan jangan
   kembali ke palet gelap pekat atau gradien pelangi.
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
`520px` dan `340px`, lalu periksa dengan mata untuk enam hal ini.

1. Tidak ada teks yang terpotong kotak atau menempel garis.
2. Tidak ada garis yang menembus node, dan tidak ada dua label yang bertumpuk.
3. Setiap konektor punya arah yang terbaca dan jarak yang sama di kedua ujungnya.
4. Manik, baris meluncur, dan lampu berada di ruang kosong atau di dalam kartunya sendiri, bukan
   di atas label.
5. Pasangan Light dan Dark sama-sama enak dibaca, tidak ada teks yang tenggelam ke latar.
   Ikon tidak menyentuh huruf, dan setiap ikon masih terbaca bentuknya pada lebar `340px`.
6. Pada bingkai diam, benda bergerak yang tersembunyi (`.gleam`, `.sweep`, `.lift`, `.tip`) tidak
   menyisakan bekas, dan lampu `.beacon` atau `.tick` masih terbaca sebagai titik redup.

Pemeriksaan gerak (frame tengah animasi) hanya bisa dipercaya kalau dirender di peramban asli.
Kalau itu belum dilakukan, tulis terus terang di ringkasan PR.

## Perintah pemeriksaan cepat sebelum push

Tiga baris di bawah cukup untuk menangkap hampir semua pelanggaran suara. Jalankan dari akar repo.

```bash
# 1. Kata ganti orang pertama tunggal di README (harus nol keluaran)
grep -nEi '\b(aku|akulah|akupun|diriku)\b' README.md

# 2. Kata ganti yang sama di dalam teks SVG (harus nol keluaran)
grep -nEi '<text[^>]*>[^<]*\b(aku|akulah|akupun|diriku)\b' .github/assets/*.svg

# 3. Sapaan lama `kamu` di README dan label SVG (harus nol keluaran sejak v2.2)
grep -nEi '\b(kamu|kepadamu|kalian)\b' README.md
grep -nEi '<text[^>]*>[^<]*\bkamu\b' .github/assets/*.svg

# 4. Titik dua di luar blok kode, tabel, dan URL (butuh grep -P, biasanya nol)
grep -nP '^(?!\s*(\||>|```|#|\$|<!--))[^:`]*: [^/]' README.md | grep -v 'http'
```

## Protect-list seam

Saat mengedit prosa, strip semua kebiasaan mesin: buzzword, klise gombal AI, kalke "yang mana"/"di
mana", konektor birokratis, em dash, CTA formulaic, dan seluruh lapis sastra (puisi, cerita,
caption galau, kalimat pembuka yang menghakimi perasaan, penutup yang menggantung manis). JANGAN
ratakan nada ngobrolnya: kalimat pendek yang dipecah, sapaan `kau`/`kelen`/`awak` yang dipakai
hemat, ungkapan stok Medan, variasi pilihan kata, dan bahasa lisan yang membumi adalah bagian dari
suara repo ini dan dilindungi.

Batasnya jelas. Tengil itu soal nada, bukan soal menyerang. Tidak ada umpatan, tidak ada hinaan
fisik atau pribadi, tidak ada candaan SARA. Kalau sebuah kalimat tidak bisa ditunjuk balik ke satu
benda nyata di repo ini, kalimat itu gugur.

### DO / DON'T suara repo ini

- DO: `Woi bujang, cak lah ko tengok ini.` (kalimat pertama README, ajakan, bukan perkenalan produk)
- DO: `Ni lah yang awak pakek buat ngurus sitasi.` (kalimat kedua, langsung ke barangnya)
- DO: `Awak pun pernah gitu. Makanya awak bikin ini, terus awak pakek sendiri.` (ngaku pernah kena, bukan muji diri)
- DON'T: `SitasiRS adalah aplikasi manajemen referensi yang membantu kamu menyusun sitasi dengan mudah.` (promosi, perkenalan produk, `kamu`)
- DO: `Kalo nulis skripsi, yang bikin palak itu bukan kalimatnya. Sitasi disuruh ganti gaya. Daftar pustaka disuruh urut ulang. Terus tiba-tiba ada satu jurnal yang udah lupa kapan terakhir dibaca. Nah, itu.`
- DO: `Dicek satu-satu? Litak, ko.` (satu kata berdiri sendiri, sapaan `ko` di ujung, godaan situasi yang semua orang kenal)
- DO: `Pakeknya gausa ribet-ribet. Buka Word, tekan Alt+M, cari referensinya, Enter.`
- DO: `Semua catatannya nongkrong di data/, sebelah SitasiRS.exe. Isinya SQLite. Jalannya di laptop sendiri.`
- DO: `Kalau mau ganti gaya dari APA ke IEEE? Sekali klik, beres.`
- DON'T: `SitasiRS menyediakan antarmuka desktop dengan tema Terang, Gelap, dan Kertas Sepia.` (gaya buku manual, walaupun katanya benar)
- DON'T: `Aplikasi menggunakan basis data SQLite dengan indeks FTS5 untuk mempercepat pencarian.` (gaya buku manual, dan istilahnya membosankan)
- DON'T: `Jam sebelas lewat, draf masih separuh jalan. Kursor berkedip seenaknya di ujung kalimat yang menggantung.` (lapis sastra)
- DON'T: `Field itu masih setia menunggu di amplopnya, seperti surat kecil yang terlipat rapi.` (simile)
- DON'T: `Selanjutnya, perlu dicatat bahwa SitasiRS merupakan sebuah solusi pengelolaan referensi yang mana hal ini memungkinkan kamu untuk...` (kalke birokratis, pola baku, `kamu`)
- DON'T: `SitasiRS nih gengs, auto gacor parah buat skripsi kamu, dijamin anti begal plagiat!!` (gaul tempelan, klise, `kamu`)
- DON'T: `Dasar penulis malas, pantas saja sitasinya kacau.` (menyerang pribadi, melanggar batas tengil)
- DON'T: memakai `kau` atau `ko` di tiap kalimat sampai bunyinya seperti orang mengomel, atau mengulang `ribet`, `kelar`, `sitasi` di semua paragraf. Variasi kata itu wajib.

## Fakta yang dijadikan bahan lelucon (bukan metafora)

Semua bahan harus bisa ditunjuk di kode, bukan dikarang. Pakai ini sebagai ganti majas.

1. Field sitasi asli nongkrong di tengah kalimat dan ikut pindah bareng dokumen
   (`wdFieldAddin = 81`, Traveling Library, `ADDIN CSL_CITATION`). Bukan gambar tempelan.
2. Semua ingatan tinggal di folder `data/` di samping `.exe`, bisa dibawa pulang,
   tak usah nitip ke server asing (mode portabel, SQLite lokal, tanpa telemetri).
3. Setiap perubahan Word dibungkus `UndoRecord`, jadi salah ketik masih bisa `Ctrl+Z`.
4. `Alt+M` tahu diri: cuma aktif saat `WINWORD.EXE` di depan, diem aja buat aplikasi lain.
5. Lencana retraksi muncul di pemilih sitasi, jadi artikel yang ditarik penerbit ketahuan
   sebelum kalimatnya kekirim.
6. Auditor baca `.docx` lama dan ngitung field yang masih idup, tanpa ngubah satu apa pun.
7. Satu thread `worker` nyimpen baris demi baris, indeks FTS5 ikut di transaksi yang sama,
   karena itu jendela gak ngadat walau lagi dipake ngetik.
8. Satu folder kecolongan kalau salin cuma `.exe`-nya. `library.sqlite`, `pdfs/`, `csl_styles/`,
   `config.toml`, `logs/`, sampai `instance.lock` ikut semua.
