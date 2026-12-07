# Panduan Drumless IEM Studio

## Instal

1. Buka [rilis GitHub](https://github.com/SimplyMar/drumless-iem-studio/releases/latest), unduh Setup.exe untuk Windows x64, lalu jalankan.
2. Pilih **Full setup with local AI** untuk memproses lagu baru. Installer menyiapkan Python, model, dan alat audio. Pilihan ini perlu internet saat setup dan GPU NVIDIA dengan driver yang mendukung CUDA. Sisakan sekitar 15 GB untuk instalasi dan beberapa sesi.
3. Untuk memutar sesi `.iem`, pilih **Playback of saved sessions**. Contoh “Carefree” tersedia di halaman rilis.
4. Buka **Drumless IEM Studio** dari Start. Kalau unduhan terputus, pilih **Set up or repair local AI** dari Start. Log ada di `%LOCALAPPDATA%\Drumless IEM Studio\runtime-setup.log`.

## Latihan

1. Masuk ke **Session → Import song**. Pilih file WAV, FLAC, MP3, atau tempel tautan YouTube yang boleh kamu gunakan.
2. Colok IEM, buka **Output**, dan pilih **Headphones** atau nama interface yang muncul di Windows. Pilih **Stereo Practice** untuk mendengar backing, click, dan cue di dua telinga.
3. Tekan **Space** untuk play atau pause. Pakai mixer untuk mengatur volume, mute, dan solo. Klik tombol **+** di Music untuk membuka stem bass, vokal, dan instrumen lainnya.
4. Tentukan **Set A** dan **Set B**, lalu aktifkan **Loop**. Untuk ubah cue, klik flag di timeline lalu pilih **Edit marker**. Kalau click terasa setengah tempo, coba **Settings → Double-time**.
5. Pilih **Session → Save session…** untuk menyimpan lagu pertama kali. Setelah itu, posisi putar, loop, dan mixer tersimpan otomatis di komputer ini. Pilih **Resume** di **Recent Sessions** untuk melanjutkan tanpa memproses lagu lagi.
6. Untuk REAPER, pakai **Session → Export to Reaper…** dan buka file `.rpp` dari folder hasil. Biarkan tujuh WAV tetap di folder yang sama.

Dalam **Live Split IEM**, kanal kiri membawa backing mono ke FOH, sedangkan kanal kanan membawa backing, click, dan cue untuk monitor. Drum asli ikut ke monitor kalau di-unmute. Pisahkan kanal kiri dan kanan di interface atau mixer.

Lewat **Output → Sound Check IEM**, tes **Backing**, **Click**, dan **Voice cue** satu per satu di level rendah. Aktifkan **Live Split IEM** untuk tes **FOH left** atau **IEM right** secara terpisah. Nilai L/R menunjukkan puncak dari tes tersebut. Klip tes bisa diputar tanpa memuat lagu. Tekan **Stop test** atau **Esc** untuk berhenti.

[Lihat screenshot dan dengarkan contoh](../README.md#hear-and-see-the-output).

## Koreksi beat grid

1. Klik **Edit beat grid** di atas timeline. Geser playhead ke ketukan pertama, lalu pilih **First beat here** untuk menetapkan awal bar 1 dalam 4/4. Gunakan **Shift** untuk menggeser semua ketukan dalam milidetik.
2. Kalau click mulai meleset, arahkan playhead ke ketukan grid yang ingin dikoreksi. Klik **Select nearest beat**, geser playhead ke posisi yang benar, lalu klik **Set anchor here**. Pasang anchor di beberapa titik untuk mengoreksi drift di antaranya.
3. Klik **Render click & cues**, lalu **Save session**. App menyimpan anchor dan grid hasil koreksi di file sesi. Setelah buka ulang, pilih anchor lewat **Edit beat grid → Anchors** untuk mengubahnya. App memakai ulang stem yang sudah dipisah. Piper dipakai jika ada ucapan yang belum tersedia di cache.

## Latihan dengan setlist

Buka **Setlist → Add saved sessions…** untuk memasukkan lagu yang sudah disimpan. Durasi dan BPM muncul di setiap lagu. Susun urutannya dengan tombol **Up** dan **Down**, lalu pakai **Next song** untuk pindah ke lagu berikutnya. Lagu dibuka dalam keadaan pause di posisi tersimpannya.
