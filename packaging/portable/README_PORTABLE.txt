SITASIRS PORTABLE - PANDUAN CEPAT
================================

1. Ekstrak SELURUH isi file .zip ini ke satu folder (mis. D:\SitasiRS atau flashdisk USB).
   Paket ini berisi tepat 6 berkas: SitasiRS.exe, PORTABLE_MODE.txt, README_PORTABLE.txt,
   THIRD_PARTY_NOTICES.md, LICENSE-MIT, dan LICENSE-APACHE.
   Pada paket dari kode sumber terbaru (CI / main), PDFium sudah tertaut statis di dalam
   SitasiRS.exe (Windows), sehingga TIDAK ada dan TIDAK memerlukan pdfium.dll.
   Catatan arsip lama: paket rilis bertag v0.1.0/v0.2.0 yang sudah terbit terdahulu
   memang berisi pdfium.dll di dalam zip-nya.
2. Klik dua kali SitasiRS.exe.
   - Tanpa instalasi. Tanpa Administrator. Tanpa menulis Registry Windows.
   - Karena PORTABLE_MODE.txt ada di sebelah SitasiRS.exe, data dibuat di folder .\data\
     di sebelah SitasiRS.exe (bukan di %LOCALAPPDATA%\SitasiRS).
3. Jika Windows menampilkan "Windows protected your PC" (SmartScreen):
   - Biner aplikasi tidak ditandatangani sertifikat kode (unsigned).
   - Untuk paket rilis resmi bertag v0.2.0 yang diunduh dari halaman GitHub Releases,
     SHA256SUMS.txt di rilis itu berisi hash SHA-256 dari berkas ZIP rilis (bukan hash
     file .exe). Cocokkan hash dari file .zip unduhan Anda sebelum diekstrak:
     Get-FileHash .\SitasiRS-v0.2.0-windows-x64-portable.zip -Algorithm SHA256
     (SHA256SUMS.txt hanya ada di halaman rilis bertag, bukan di dalam zip ini.)
   - Setelah yakin berkas berasal dari sumber resmi, klik "More info" -> "Run anyway".
4. Memindahkan ke USB atau PC lain (mode portabel):
   Tutup aplikasi SEPENUHNYA lewat File -> Keluar (Ctrl+Q) atau menu Keluar pada ikon baki
   sistem (pada paket yang sudah memuat fitur baki sistem, tombol X dapat menutup jendela ke
   baki sistem, bukan mematikan proses), lalu salin SELURUH folder beserta subfolder data\.
   Path PDF di basis data disimpan relatif terhadap folder data.
5. Integrasi Microsoft Word Desktop di Windows:
   Buka Microsoft Word secara normal (jangan Run as administrator agar selevel izinnya
   dengan SitasiRS). Saat Word menjadi jendela aktif, tekan Alt+M untuk membuka Quick
   Citation Picker. Jika bentrok dengan KeyTip Mailings bawaan Word, ganti pintasan di
   Pengaturan bagian Word & Jendela menjadi Alt+Shift+M (pilihan lain: Ctrl+Shift+M atau
   F9), lalu klik Simpan Pengaturan.
6. Mematikan minimalkan ke baki sistem (untuk paket yang sudah memuat fitur baki sistem):
   Buka Pengaturan -> Word & Jendela, nonaktifkan opsi "Minimalkan ke baki sistem",
   lalu klik Simpan Pengaturan. Setelah itu tombol X langsung menutup aplikasi.

==============================================================
ATRIBUSI DAN LISENSI ASET BAWAAN DI DALAM SitasiRS.exe
==============================================================
Aplikasi SitasiRS dan kodenya: MIT OR Apache-2.0 (lihat LICENSE-MIT dan LICENSE-APACHE).
Pustaka SQLite (libsqlite3): public domain, melalui rusqlite (MIT).
PDFium (tertaut statis di dalam SitasiRS.exe pada Windows; tidak ada pdfium.dll terpisah):
Sumber PDFium: https://pdfium.googlesource.com/pdfium/ (https://github.com/chromium/pdfium)
Pustaka statis build terpin dari https://github.com/kernoeb/pdfium-static tag chromium/8196
(pdfium-windows-x64.lib, SHA-256 diverifikasi di CI; non-Windows CI memakai libpdfium.so dinamis).
Lisensi: BSD-3-Clause (dan Apache-2.0 untuk komponen terkait di LICENSE PDFium).
Teks lisensi dan pemberitahuan hak cipta PDFium disertakan UTUH di dalam file
THIRD_PARTY_NOTICES.md yang berada satu folder di dalam paket zip ini.
Catatan sejarah: paket rilis v0.1.0 dan v0.2.0 yang sudah terbit dahulu memang berisi pdfium.dll
dari bblanchon/pdfium-binaries chromium/8206; itu adalah fakta arsip rilis lama tersebut.

Font monospace bundel: JetBrains Mono Regular
Sumber: https://github.com/JetBrains/JetBrainsMono
Lisensi font (OFL-1.1) lengkap:

Copyright 2020 The JetBrains Mono Project Authors (https://github.com/JetBrains/JetBrainsMono)

This Font Software is licensed under the SIL Open Font License, Version 1.1.
This license is copied below, and is also available with a FAQ at:
https://openfontlicense.org


-----------------------------------------------------------
SIL OPEN FONT LICENSE Version 1.1 - 26 February 2007
-----------------------------------------------------------

PREAMBLE
The goals of the Open Font License (OFL) are to stimulate worldwide
development of collaborative font projects, to support the font creation
efforts of academic and linguistic communities, and to provide a free and
open framework in which fonts may be shared and improved in partnership
with others.

The OFL allows the licensed fonts to be used, studied, modified and
redistributed freely as long as they are not sold by themselves. The
fonts, including any derivative works, can be bundled, embedded, 
redistributed and/or sold with any software provided that any reserved
names are not used by derivative works. The fonts and derivatives,
however, cannot be released under any other type of license. The
requirement for fonts to remain under this license does not apply
to any document created using the fonts or their derivatives.

DEFINITIONS
"Font Software" refers to the set of files released by the Copyright
Holder(s) under this license and clearly marked as such. This may
include source files, build scripts and documentation.

"Reserved Font Name" refers to any names specified as such after the
copyright statement(s).

"Original Version" refers to the collection of Font Software components as
distributed by the Copyright Holder(s).

"Modified Version" refers to any derivative made by adding to, deleting,
or substituting -- in part or in whole -- any of the components of the
Original Version, by changing formats or by porting the Font Software to a
new environment.

"Author" refers to any designer, engineer, programmer, technical
writer or other person who contributed to the Font Software.

PERMISSION & CONDITIONS
Permission is hereby granted, free of charge, to any person obtaining
a copy of the Font Software, to use, study, copy, merge, embed, modify,
redistribute, and sell modified and unmodified copies of the Font
Software, subject to the following conditions:

1) Neither the Font Software nor any of its individual components,
in Original or Modified Versions, may be sold by itself.

2) Original or Modified Versions of the Font Software may be bundled,
redistributed and/or sold with any software, provided that each copy
contains the above copyright notice and this license. These can be
included either as stand-alone text files, human-readable headers or
in the appropriate machine-readable metadata fields within text or
binary files as long as those fields can be easily viewed by the user.

3) No Modified Version of the Font Software may use the Reserved Font
Name(s) unless explicit written permission is granted by the corresponding
Copyright Holder. This restriction only applies to the primary font name as
presented to the users.

4) The name(s) of the Copyright Holder(s) or the Author(s) of the Font
Software shall not be used to promote, endorse or advertise any
Modified Version, except to acknowledge the contribution(s) of the
Copyright Holder(s) and the Author(s) or with their explicit written
permission.

5) The Font Software, modified or unmodified, in part or in whole,
must be distributed entirely under this license, and must not be
distributed under any other license. The requirement for fonts to
remain under this license does not apply to any document created
using the Font Software.

TERMINATION
This license becomes null and void if any of the above conditions are
not met.

DISCLAIMER
THE FONT SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO ANY WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT
OF COPYRIGHT, PATENT, TRADEMARK, OR OTHER RIGHT. IN NO EVENT SHALL THE
COPYRIGHT HOLDER BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY,
INCLUDING ANY GENERAL, SPECIAL, INDIRECT, INCIDENTAL, OR CONSEQUENTIAL
DAMAGES, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
FROM, OUT OF THE USE OR INABILITY TO USE THE FONT SOFTWARE OR FROM
OTHER DEALINGS IN THE FONT SOFTWARE.


Berkas data XML gaya (.csl) dan locale (id-ID, en-US) resmi CSL yang dibundel berasal dari:
https://github.com/citation-style-language/styles dan https://github.com/citation-style-language/locales
Lisensi berkas data .csl dan locales tersebut: Creative Commons Attribution-ShareAlike 3.0 Unported
(CC BY-SA 3.0) - https://creativecommons.org/licenses/by-sa/3.0/ (tag <rights> lisensi lengkap dan
atribusi pembuat tetap disimpan utuh di dalam berkas XML tersebut). Kode aplikasi Rust SitasiRS
tetap dilisensikan MIT OR Apache-2.0.
