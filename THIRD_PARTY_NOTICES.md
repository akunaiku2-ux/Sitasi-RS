# THIRD-PARTY NOTICES — Data Aset dan Pustaka Pihak Ketiga

Dokumen ini mencatat komponen pihak ketiga (aset data non-kode yang dibundel ke dalam aplikasi serta pustaka pihak ketiga utama). Kode aplikasi SitasiRS sendiri dilisensikan sebagai **`MIT OR Apache-2.0`** (`LICENSE-MIT` dan `LICENSE-APACHE`).

## 1. Font JetBrains Mono — Lisensi SIL Open Font License 1.1

- **Berkas fisik yang dibundel di repositori dan biner:**
  - `assets/fonts/JetBrainsMono-Regular.ttf` (270.224 byte)
  - `assets/fonts/LICENSE-OFL.txt` (4.399 byte — teks lisensi OFL 1.1 utuh dari sumbernya)
- **Sumber:** Repositori resmi JetBrains, `https://github.com/JetBrains/JetBrainsMono` (branch `master`, folder `fonts/ttf/JetBrainsMono-Regular.ttf` dan `OFL.txt`, diambil pada 2026-12-20).
- **Lisensi:** SIL Open Font License, Version 1.1 (`OFL-1.1`), seperti tercantum di repositori sumber dan di berkas `assets/fonts/LICENSE-OFL.txt`. OFL 1.1 secara eksplisit mengizinkan penyematan (*embedding*) font ke dalam dokumen dan aplikasi perangkat lunak tanpa mewajibkan perangkat lunak tersebut berlisensi OFL; kewajibannya adalah menyertakan lisensi font saat mendistribusikan berkas font itu sendiri dan tidak menjual font secara terpisah sebagai produk font mandiri. Teks lisensinya disertakan penuh di `assets/fonts/LICENSE-OFL.txt` dan dicantumkan pula dalam berkas distribusi paket rilis maupun dokumentasi ini (`README.md`/`THIRD_PARTY_NOTICES.md` dan isi `README_PORTABLE.txt`).
- **Penggunaan di aplikasi:** Font dimuat ke `egui` lewat `FontData` melalui `include_bytes!("../../../assets/fonts/JetBrainsMono-Regular.ttf")` di `crates/desktop-ui/src/lib.rs` (`run_gui_app`) sebagai font utama keluarga `FontFamily::Monospace` (`JetBrainsMono` di indeks pertama, fallback font monospace bawaan egui tetap dipertahankan — dipakai untuk teks monospace, pratinjau BibTeX/RIS, nomor DOI, SHA-256) sehingga tampilan konsisten di semua PC Windows tanpa perlu instalasi font.

## 2. Berkas XML Gaya dan Locale CSL — CC BY-SA 3.0

- **Berkas fisik XML yang dibundel di repositori dan di-embed ke biner (`assets/csl/` dan `assets/locales/`):**
  - `assets/csl/apa.csl` — *APA Style 7th edition* (id `http://www.zotero.org/styles/apa`, 85.730 byte)
  - `assets/csl/apa-6th-edition.csl` — *APA Style 6th edition* (58.553 byte — disertakan sebagai variasi bonus)
  - `assets/csl/ieee.csl` — *IEEE Reference Guide version 11.29.2023* (17.551 byte)
  - `assets/csl/nlm-citation-sequence-brackets.csl` — *NLM/Vancouver: Citing Medicine 2nd edition (citation-sequence, brackets)* (18.248 byte — sitasi `[1]` dan daftar pustaka `[1]`, dipakai untuk pilihan gaya `Vancouver`)
  - `assets/csl/nlm-citation-sequence.csl` — *NLM/Vancouver: Citing Medicine 2nd edition (citation-sequence)* (18.088 byte — varian NLM/Vancouver default tanpa kurung pada label daftar, juga dapat dipilih)
  - `assets/csl/harvard-cite-them-right.csl` — *Cite Them Right 12th edition (author-date/Harvard)* (10.747 byte — gaya *Harvard*)
  - `assets/csl/chicago-author-date.csl` — *Chicago Manual of Style 18th edition (author-date)* (167.761 byte — gaya *Chicago Author-Date*)
  - `assets/csl/chicago-notes.csl` — *Chicago Manual of Style 18th edition (notes without bibliography)* (197.494 byte — gaya *Chicago Notes*)
  - `assets/csl/modern-language-association.csl` — *MLA Handbook 9th edition (in-text citations)* (44.381 byte — gaya *MLA 9*)
  - `assets/locales/locales-id-ID.xml` — Locale Bahasa Indonesia (25.245 byte)
  - `assets/locales/locales-en-US.xml` — Locale Bahasa Inggris Amerika Serikat (32.649 byte)
- **Sumber:**
  - Gaya `.csl`: `https://github.com/citation-style-language/styles` (branch `master`, snapshot diambil 2026-12-20).
  - Locale `.xml`: `https://github.com/citation-style-language/locales` (branch `master`, diambil 2026-12-20).
- **Lisensi:**
  - Seluruh 2.868 berkas gaya independen di root repositori `citation-style-language/styles` (termasuk kesembilan berkas `.csl` di atas) mencantumkan tag lisensi `<rights license="http://creativecommons.org/licenses/by-sa/3.0/">` — yaitu **Creative Commons Attribution-ShareAlike 3.0 Unported (CC BY-SA 3.0)**.
  - Berkas locale `locales-en-US.xml` dan `locales-id-ID.xml` juga mencantumkan tag `<rights license="http://creativecommons.org/licenses/by-sa/3.0/">` di dalam `<info>` — **CC BY-SA 3.0** (termasuk nama para penerjemah locale `id-ID` yang tertera di tag `<translator>` — semuanya dipertahankan utuh tanpa dihapus!).
- **Catatan penyesuaian kecil terhadap berkas XML (transparansi CC BY-SA 3.0):** Seluruh elemen `<title>` (judul gaya), nama pembuat `<author><name>` (dan `<contributor><name>` bila ada), `<rights>` beserta URL lisensi `http://creativecommons.org/licenses/by-sa/3.0/`, dan atribusi sumber asli dipertahankan secara utuh. Demi menaati aturan privasi ketat proyek SitasiRS bahwa **tidak boleh ada alamat email pribadi siapa pun di dalam repositori publik ini** (§2.1 `docs/MASTER_PROMPT.md`), sub-elemen kontak `<email>...</email>` yang kebetulan tercantum pada `<author>` beberapa penulis gaya di berkas XML asli (`apa.csl`, `apa-6th-edition.csl`, `ieee.csl`, `nlm-citation-sequence.csl`, dan `nlm-citation-sequence-brackets.csl` — total 12 elemen `<email>`) **dihilangkan** dari salinan XML yang kami bundel, tanpa mengubah satu pun aturan format sitasi (`<style>`, `<citation>`, `<bibliography>`, `<macro>`, `<terms>`). Atribusi berbasis nama dan lisensi CC BY-SA 3.0 tetap lengkap.
- **Pemisahan data XML dan kode aplikasi:** Berkas `.csl` dan `locales-*.xml` adalah **berkas data standar aturan format sitasi XML** (karya dokumenter/definisi gaya, bukan source code program Rust). Seluruh berkas ini tetap membawa elemen `<rights license="...">`, `<title>`, dan nama `<author><name>` asli; perubahan tunggal hanya penghapusan `<email>` yang diumumkan secara eksplisit pada 5 berkas di atas, dan mencantumkan atribusi ini di `THIRD_PARTY_NOTICES.md`. Lisensi CC BY-SA 3.0 berlaku terhadap berkas data `.csl`/locale tersebut dan setiap karya adaptasi XML darinya; kode aplikasi Rust yang memuat berkas data tersebut tetap dilisensikan `MIT OR Apache-2.0` sesuai lisensi proyek. Pengguna dapat memuat berkas `.csl` miliknya sendiri tanpa batasan.

## 3. Indeks Katalog Gaya CSL (`assets/csl-catalog.json`)

- **Ukuran dan komposisi yang sebenarnya (dibangkitkan langsung dari tarball resmi `citation-style-language/styles` `master` tanggal 2026-12-20):**
  - **`total_count = 10.876`** entri gaya `.csl` unik di katalog luring:
    - **`independent_count = 2.868`** berkas `.csl` independen di root repositori (`<stem>.csl`).
    - **`dependent_count = 8.008`** berkas `.csl` dependen jurnal/masyarakat ilmiah di subfolder `dependent/` (`dependent/<stem>.csl`) — keseluruhan **8.008 entri ini memiliki field `parent`** yang diambil secara nyata dari tag `<link rel="independent-parent" href="...">` di dalam masing-masing XML gaya tersebut!
  - Setiap entri di JSON (`entries`) memiliki struktur lengkap: `{"id", "title", "path", "parent", "format"}` — judul diambil dari elemen `<title>` resmi berkas `.csl` terkait, `path` adalah lokasi persis di repositori (`apa.csl` atau `dependent/<nama>.csl`), dan `format` berasal dari atribut `citation-format` elemen `<category>` bila ada.
  - Daftar `bundled_styles` berisi sembilan `id` gaya XML yang sudah dibundel di dalam biner untuk penggunaan langsung tanpa internet.

## 4. PDFium (statis di Windows) dan SQLite (`libsqlite3`)

- **PDFium di Windows pada build saat ini (pasca-`v0.2.0`): tertaut statis ke dalam `SitasiRS.exe`:**
  - `SitasiRS.exe` Windows untuk kode saat ini menautkan PDFium **secara statis di dalam biner `.exe`** melalui `pdfium-render` 0.9.7 fitur `static` dan `bind_to_statically_linked_library()`. Paket tidak memuat, tidak mengekstrak, dan tidak memerlukan `pdfium.dll` terpisah.
  - Pada job Windows di GitHub Actions (`ci.yml` dan `release-windows.yml`), build mengunduh pustaka statis Windows x64 terpin dari `https://github.com/kernoeb/pdfium-static` rilis tag `chromium/8196`, berkas `pdfium-windows-x64.lib` (`33.149.474` byte / `33149474` byte), dan mewajibkan verifikasi SHA-256 tepat `8c0436841454a637523c18d8d6408df7d317aad124e5d9238291f35b746d5684` serta ukuran berkas sebelum disalin sebagai `pdfium.lib` ke folder `PDFIUM_STATIC_LIB_PATH` (`runner.temp/pdfium-lib` yang hanya berisi `pdfium.lib`). Penautan menggunakan CRT statis MSVC (`+crt-static` dan `libcpmt.lib`).
  - **Isi paket `.zip` portabel 6 berkas baru (flat, tanpa `pdfium.dll`):** `SitasiRS.exe` (sudah berisi PDFium statis), `PORTABLE_MODE.txt`, `README_PORTABLE.txt`, `THIRD_PARTY_NOTICES.md` (berkas ini, sehingga teks lisensi PDFium ikut disertakan bersama distribusi biner statis), `LICENSE-MIT`, dan `LICENSE-APACHE`.
- **Pemakaian PDFium pada Ubuntu / non-Windows (tetap dinamis):**
  - Untuk menjalankan unit & integrasi test non-GUI di `ubuntu-latest` CI, CI mengunduh `libpdfium.so` dinamis dari `https://github.com/bblanchon/pdfium-binaries` tag terpin `chromium/8206` (`pdfium-linux-x64.tgz`, SHA-256 `d9a0530e58ba813240eb699ad47c1c699e4dd6f967941b4a76ca1e9e61f38d89`) — fitur `static` `pdfium-render` **tidak** diaktifkan di luar target Windows.
- **Fakta historis paket rilis lama (tidak diubah):**
  - Rilis GitHub `v0.1.0` dan `v0.2.0` yang sudah terbit secara historis memang berisi `pdfium.dll` dinamis (`pdfium.dll` diambil dari arsip `bblanchon/pdfium-binaries` `chromium/8206` `pdfium-win-x64.tgz` SHA-256 `6b24b1d1247e2471ef90042546ec8500bffc3d6948b03c367bc148e87dd45489`, di samping `SitasiRS.exe` di zip 6 file lama) dengan ukuran zip dan SHA-256 yang tercatat di catatan rilis lama. Pembaruan penautan statis ini hanya berlaku untuk kode sumber pasca-`v0.2.0` dan tidak mengubah aset rilis lama tersebut.
- **Lisensi PDFium (`BSD-3-Clause`, dengan komponen terkait berlisensi `Apache-2.0` di dalam teks lisensi resmi PDFium):**
  - PDFium berasal dari proyek PDFium (`https://pdfium.googlesource.com/pdfium/`, mirror GitHub `https://github.com/chromium/pdfium`). Paket Rust `pdfium-render` yang menghubungkan Rust ke PDFium dilisensikan **MIT OR Apache-2.0**.
  - Berikut adalah isi lengkap berkas resmi `LICENSE` PDFium (dimasukkan verbatim tanpa pengubahan, untuk memenuhi kewajiban reproduksi pemberitahuan hak cipta dan syarat lisensi pada distribusi biner — termasuk distribusi biner dengan PDFium yang tertaut statis):

```text
// Copyright 2014 The PDFium Authors
//
// Redistribution and use in source and binary forms, with or without
// modification, are permitted provided that the following conditions are
// met:
//
//    * Redistributions of source code must retain the above copyright
// notice, this list of conditions and the following disclaimer.
//    * Redistributions in binary form must reproduce the above
// copyright notice, this list of conditions and the following disclaimer
// in the documentation and/or other materials provided with the
// distribution.
//    * Neither the name of Google Inc. nor the names of its
// contributors may be used to endorse or promote products derived from
// this software without specific prior written permission.
//
// THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
// "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
// LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
// A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
// OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
// SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
// LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
// DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
// THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
// (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
// OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.


                                 Apache License
                           Version 2.0, January 2004
                        https://www.apache.org/licenses/

   TERMS AND CONDITIONS FOR USE, REPRODUCTION, AND DISTRIBUTION

   1. Definitions.

      "License" shall mean the terms and conditions for use, reproduction,
      and distribution as defined by Sections 1 through 9 of this document.

      "Licensor" shall mean the copyright owner or entity authorized by
      the copyright owner that is granting the License.

      "Legal Entity" shall mean the union of the acting entity and all
      other entities that control, are controlled by, or are under common
      control with that entity. For the purposes of this definition,
      "control" means (i) the power, direct or indirect, to cause the
      direction or management of such entity, whether by contract or
      otherwise, or (ii) ownership of fifty percent (50%) or more of the
      outstanding shares, or (iii) beneficial ownership of such entity.

      "You" (or "Your") shall mean an individual or Legal Entity
      exercising permissions granted by this License.

      "Source" form shall mean the preferred form for making modifications,
      including but not limited to software source code, documentation
      source, and configuration files.

      "Object" form shall mean any form resulting from mechanical
      transformation or translation of a Source form, including but
      not limited to compiled object code, generated documentation,
      and conversions to other media types.

      "Work" shall mean the work of authorship, whether in Source or
      Object form, made available under the License, as indicated by a
      copyright notice that is included in or attached to the work
      (an example is provided in the Appendix below).

      "Derivative Works" shall mean any work, whether in Source or Object
      form, that is based on (or derived from) the Work and for which the
      editorial revisions, annotations, elaborations, or other modifications
      represent, as a whole, an original work of authorship. For the purposes
      of this License, Derivative Works shall not include works that remain
      separable from, or merely link (or bind by name) to the interfaces of,
      the Work and Derivative Works thereof.

      "Contribution" shall mean any work of authorship, including
      the original version of the Work and any modifications or additions
      to that Work or Derivative Works thereof, that is intentionally
      submitted to Licensor for inclusion in the Work by the copyright owner
      or by an individual or Legal Entity authorized to submit on behalf of
      the copyright owner. For the purposes of this definition, "submitted"
      means any form of electronic, verbal, or written communication sent
      to the Licensor or its representatives, including but not limited to
      communication on electronic mailing lists, source code control systems,
      and issue tracking systems that are managed by, or on behalf of, the
      Licensor for the purpose of discussing and improving the Work, but
      excluding communication that is conspicuously marked or otherwise
      designated in writing by the copyright owner as "Not a Contribution."

      "Contributor" shall mean Licensor and any individual or Legal Entity
      on behalf of whom a Contribution has been received by Licensor and
      subsequently incorporated within the Work.

   2. Grant of Copyright License. Subject to the terms and conditions of
      this License, each Contributor hereby grants to You a perpetual,
      worldwide, non-exclusive, no-charge, royalty-free, irrevocable
      copyright license to reproduce, prepare Derivative Works of,
      publicly display, publicly perform, sublicense, and distribute the
      Work and such Derivative Works in Source or Object form.

   3. Grant of Patent License. Subject to the terms and conditions of
      this License, each Contributor hereby grants to You a perpetual,
      worldwide, non-exclusive, no-charge, royalty-free, irrevocable
      (except as stated in this section) patent license to make, have made,
      use, offer to sell, sell, import, and otherwise transfer the Work,
      where such license applies only to those patent claims licensable
      by such Contributor that are necessarily infringed by their
      Contribution(s) alone or by combination of their Contribution(s)
      with the Work to which such Contribution(s) was submitted. If You
      institute patent litigation against any entity (including a
      cross-claim or counterclaim in a lawsuit) alleging that the Work
      or a Contribution incorporated within the Work constitutes direct
      or contributory patent infringement, then any patent licenses
      granted to You under this License for that Work shall terminate
      as of the date such litigation is filed.

   4. Redistribution. You may reproduce and distribute copies of the
      Work or Derivative Works thereof in any medium, with or without
      modifications, and in Source or Object form, provided that You
      meet the following conditions:

      (a) You must give any other recipients of the Work or
          Derivative Works a copy of this License; and

      (b) You must cause any modified files to carry prominent notices
          stating that You changed the files; and

      (c) You must retain, in the Source form of any Derivative Works
          that You distribute, all copyright, patent, trademark, and
          attribution notices from the Source form of the Work,
          excluding those notices that do not pertain to any part of
          the Derivative Works; and

      (d) If the Work includes a "NOTICE" text file as part of its
          distribution, then any Derivative Works that You distribute must
          include a readable copy of the attribution notices contained
          within such NOTICE file, excluding those notices that do not
          pertain to any part of the Derivative Works, in at least one
          of the following places: within a NOTICE text file distributed
          as part of the Derivative Works; within the Source form or
          documentation, if provided along with the Derivative Works; or,
          within a display generated by the Derivative Works, if and
          wherever such third-party notices normally appear. The contents
          of the NOTICE file are for informational purposes only and
          do not modify the License. You may add Your own attribution
          notices within Derivative Works that You distribute, alongside
          or as an addendum to the NOTICE text from the Work, provided
          that such additional attribution notices cannot be construed
          as modifying the License.

      You may add Your own copyright statement to Your modifications and
      may provide additional or different license terms and conditions
      for use, reproduction, or distribution of Your modifications, or
      for any such Derivative Works as a whole, provided Your use,
      reproduction, and distribution of the Work otherwise complies with
      the conditions stated in this License.

   5. Submission of Contributions. Unless You explicitly state otherwise,
      any Contribution intentionally submitted for inclusion in the Work
      by You to the Licensor shall be under the terms and conditions of
      this License, without any additional terms or conditions.
      Notwithstanding the above, nothing herein shall supersede or modify
      the terms of any separate license agreement you may have executed
      with Licensor regarding such Contributions.

   6. Trademarks. This License does not grant permission to use the trade
      names, trademarks, service marks, or product names of the Licensor,
      except as required for reasonable and customary use in describing the
      origin of the Work and reproducing the content of the NOTICE file.

   7. Disclaimer of Warranty. Unless required by applicable law or
      agreed to in writing, Licensor provides the Work (and each
      Contributor provides its Contributions) on an "AS IS" BASIS,
      WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or
      implied, including, without limitation, any warranties or conditions
      of TITLE, NON-INFRINGEMENT, MERCHANTABILITY, or FITNESS FOR A
      PARTICULAR PURPOSE. You are solely responsible for determining the
      appropriateness of using or redistributing the Work and assume any
      risks associated with Your exercise of permissions under this License.

   8. Limitation of Liability. In no event and under no legal theory,
      whether in tort (including negligence), contract, or otherwise,
      unless required by applicable law (such as deliberate and grossly
      negligent acts) or agreed to in writing, shall any Contributor be
      liable to You for damages, including any direct, indirect, special,
      incidental, or consequential damages of any character arising as a
      result of this License or out of the use or inability to use the
      Work (including but not limited to damages for loss of goodwill,
      work stoppage, computer failure or malfunction, or any and all
      other commercial damages or losses), even if such Contributor
      has been advised of the possibility of such damages.

   9. Accepting Warranty or Additional Liability. While redistributing
      the Work or Derivative Works thereof, You may choose to offer,
      and charge a fee for, acceptance of support, warranty, indemnity,
      or other liability obligations and/or rights consistent with this
      License. However, in accepting such obligations, You may act only
      on Your own behalf and on Your sole responsibility, not on behalf
      of any other Contributor, and only if You agree to indemnify,
      defend, and hold each Contributor harmless for any liability
      incurred by, or claims asserted against, such Contributor by reason
      of your accepting any such warranty or additional liability.

   END OF TERMS AND CONDITIONS

   APPENDIX: How to apply the Apache License to your work.

      To apply the Apache License to your work, attach the following
      boilerplate notice, with the fields enclosed by brackets "[]"
      replaced with your own identifying information. (Don't include
      the brackets!)  The text should be enclosed in the appropriate
      comment syntax for the file format. We also recommend that a
      file or class name and description of purpose be included on the
      same "printed page" as the copyright notice for easier
      identification within third-party archives.

   Copyright [yyyy] [name of copyright owner]

   Licensed under the Apache License, Version 2.0 (the "License");
   you may not use this file except in compliance with the License.
   You may obtain a copy of the License at

       https://www.apache.org/licenses/LICENSE-2.0

   Unless required by applicable law or agreed to in writing, software
   distributed under the License is distributed on an "AS IS" BASIS,
   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
   See the License for the specific language governing permissions and
   limitations under the License.
```

## 5. SQLite dan Crate Rust Lainnya

- **SQLite (`rusqlite` `bundled`):** kode amalgamasi SQLite dikompilasi dari crate `libsqlite3-sys` (lisensi crate MIT). Kode SQLite itu sendiri berada di **domain publik** (`https://www.sqlite.org/copyright.html`).
- Seluruh dependensi Rust lainnya merupakan crate open-source permisif di crates.io (MIT, MIT OR Apache-2.0, Apache-2.0, BSD-3-Clause, ISC, Zlib, Unicode-3.0, dll.), diverifikasi oleh `cargo-deny` pada setiap eksekusi workflow CI (`deny.toml` menetapkan daftar eksplisit `licenses.allow` yang hanya memuat lisensi open-source permisif/kompatibel di bawah ini).
