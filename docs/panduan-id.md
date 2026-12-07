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
5. Sebelum pindah lagu, pilih **Session → Save session…**. Lanjut lewat **Session → Open saved session…**. Audio, posisi putar, loop, mixer, dan marker tersimpan dalam file `.iem`, jadi AI tidak perlu memproses lagu lagi.
6. Untuk REAPER, pakai **Session → Export to Reaper…** dan buka file `.rpp` dari folder hasil. Biarkan tujuh WAV tetap di folder yang sama.

Dalam **Live Split IEM**, kanal kiri membawa backing mono ke FOH, sedangkan kanal kanan membawa backing, click, dan cue untuk monitor. Drum asli ikut ke monitor kalau di-unmute. Pisahkan kanal kiri dan kanan di interface atau mixer.

Lewat **Output → Sound Check IEM**, tes **Backing**, **Click**, dan **Voice cue** satu per satu di level rendah. Aktifkan **Live Split IEM** untuk tes **FOH left** atau **IEM right** secara terpisah. Nilai L/R menunjukkan puncak dari tes tersebut. Klip tes bisa diputar tanpa memuat lagu. Tekan **Stop test** atau **Esc** untuk berhenti.

[Lihat screenshot dan dengarkan contoh](../README.md#hear-and-see-the-output).
