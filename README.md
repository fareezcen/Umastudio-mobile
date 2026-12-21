# UmaStudio Mobile

Editor 3D ringan untuk menyusun model *low-poly* di Android. Inti Rust menghasilkan mesh, memeriksa data proyek, serta menghitung transformasi untuk ekspor ke Blender. Editor berjalan offline dan dilengkapi contoh Pulau Suar.

<img src="downloads/mobile.png" alt="Editor UmaStudio menampilkan mercusuar, pepohonan, dan pulau kecil di layar ponsel" width="260" align="right">

## Unduh versi uji 0.1.0

- [APK Android](https://github.com/fareezcen/Umastudio-mobile/raw/refs/heads/main/downloads/UmaStudio-debug.apk) · sekitar 221 KiB
- [Editor HTML offline](https://github.com/fareezcen/Umastudio-mobile/raw/refs/heads/main/downloads/UmaStudio.html) · unduh lalu buka di browser yang mendukung WebGL
- [Contoh untuk Blender desktop](https://github.com/fareezcen/Umastudio-mobile/raw/refs/heads/main/downloads/Pulau-Suar.blend)
- [Checksum SHA-256](downloads/SHA256SUMS)

Target Android 7.0+ mencakup perangkat **32-bit dan 64-bit** dengan WebView yang mendukung WebAssembly dan WebGL. Gunakan Android System WebView atau Chrome terbaru yang tersedia. Rust dibangun untuk `wasm32-unknown-unknown`. APK memakai WebView sistem tanpa pustaka native khusus ABI. Dukungan aktual juga bergantung pada GPU dan versi WebView. APK ini ditandatangani dengan kunci debug untuk pengujian. Pemasangan pada perangkat Android 32-bit fisik belum diverifikasi.

## Mulai membuat model

1. Ketuk judul **Pulau Suar** untuk membuka menu proyek. Pilih **Proyek baru** untuk memulai dari kosong.
2. Pilih **Tambah** untuk menyisipkan satu dari sembilan bentuk. Ketuk objek di kanvas atau pilih dari **Objek**.
3. Pilih alat di kiri, lalu seret. Urutannya dari atas adalah orbit, geser objek, putar, skala, dan geser kamera. Cubit untuk zoom dan geser dua jari untuk memindahkan kamera.
4. Di **Properti**, ubah nama, angka X/Y/Z, dan warna. Ukuran minimum tiap sumbu 0,01. Tombol bingkai di kanan menampilkan semua objek.
5. Ketuk tombol unduh. Simpan **.uma.json** untuk membuka kembali seluruh proyek atau **.obj** untuk Blender. Hanya proyek terakhir yang tersimpan otomatis. Simpan salinan sebelum mengganti proyek atau menghapus aplikasi.

<br clear="right">

## Alur kerja Blender

Di Blender desktop, pilih **File → Import → Wavefront (.obj)**. Ekspor menyimpan objek yang terlihat sebagai mesh segitiga dengan transformasi yang sudah diterapkan dan atribut warna per verteks. Untuk menampilkan warna, pilih *Solid → Color → Attribute* jika tersedia. Dukungan warna OBJ berbeda antarimportir. Contoh `Pulau-Suar.blend` sudah memiliki material yang dibuat dari atribut warna.

UmaStudio adalah editor bentuk dasar. Versi ini belum membaca atau menulis format `.blend` secara langsung, mengedit verteks individual, melakukan rigging, atau menjalankan mesin Blender. Batas satu proyek adalah 128 objek, 64 KiB JSON, dan 30 langkah riwayat di sesi aktif.

## ChatGPT dan Codex

Buka **Asisten AI → Salin instruksi**. Buka ChatGPT atau Codex, tempel instruksi, dan tambahkan ide seperti *buat roket merah putih dengan tiga kaki*. Minta jawaban dalam bentuk array JSON. Tempel jawaban ke UmaStudio, pilih **Periksa JSON**, lalu periksa nama dan jumlah objek. Pilih untuk menambahkan atau mengganti model.

Ini alur salin-tempel manual. Aplikasi tidak memanggil API, menyimpan kunci, menjalankan kode dari jawaban, atau mengirim proyek otomatis. Layanan eksternal membutuhkan koneksi dan mungkin memerlukan akun. Maksimum 64 objek per jawaban.

## Build

Gunakan Linux, Node.js 20+, npm, Rust 1.88 atau lebih baru, dan rustup. Three.js dan ikon Lucide dibundel saat build. Lisensi keduanya disertakan di HTML.

```sh
rustup target add wasm32-unknown-unknown
npm ci
npm run build
```

Hasilnya `dist/assets/UmaStudio.html`. Untuk APK, pasang JDK 17 atau 21, Android SDK Platform 35 dan Build Tools 35.0.0. Arahkan `ANDROID_HOME` ke direktori absolut SDK kemudian jalankan `npm run apk`. Hasilnya `dist/UmaStudio-debug.apk`. Skrip membuat kunci debug lokal di `dist/debug.keystore`. Android memerlukan tanda tangan yang sama untuk memasang pembaruan. Ekspor proyek terlebih dahulu sebelum mengganti pemasangan dengan build dari kunci berbeda.

## Verifikasi

- `cargo test --locked` memeriksa geometri, orientasi muka, validasi proyek, indeks dan transformasi OBJ.
- `npm test` juga membangun HTML dan menjalankan uji interaksi dengan Python 3, Playwright dan Chromium. Pasang lewat `python -m pip install playwright` dalam lingkungan virtual. Jika Chromium belum tersedia, jalankan `python -m playwright install chromium`.
- Setelah `npm test`, jalankan `blender -b --factory-startup --python-exit-code 1 --python tests/blender.py` dengan Blender 4.3 untuk mengimpor OBJ hasil editor, memeriksa mesh dan warna, membuat material, menyimpan dan membuka ulang contoh di `dist/`.
- `npm run apk` memeriksa tanda tangan APK dengan apksigner dan informasi paket dengan aapt. Untuk memeriksa unduhan yang disertakan, jalankan `cd downloads && sha256sum -c SHA256SUMS`.
