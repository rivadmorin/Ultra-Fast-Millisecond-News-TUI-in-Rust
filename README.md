# 🚀 Live News TUI: The Ultimate Terminal Intelligence Aggregator

**Live News TUI** adalah platform agregator berita berbasis Terminal User Interface (TUI) tingkat elit. Dirancang untuk kecepatan milidetik, privasi mutlak, dan estetika profesional kelas workstation. Aplikasi ini mengkombinasikan ketangguhan sistem asinkron **Rust** dengan arsitektur penyimpanan **SQLite WAL** dan mesin pencarian **FTS5** internal untuk menghadirkan berita secara stealth, cepat, dan efisien.

---

## ✨ Fitur Unggulan (Elite Features)

### ⚡ Performa Workstation Asinkron & Stealth
- **Pure Rust Engine**: Dibangun sepenuhnya menggunakan Rust asinkron (`tokio` & `futures`) untuk menjamin performa tanpa jeda dan konsumsi memori minimal. Bebas dependensi Python/PyO3.
- **Stealth Scraper**: Pengambilan berita non-blocking secara paralel menggunakan `reqwest`. Dilengkapi dengan penyamaran User-Agent modern dan algoritma retry exponential backoff (3 kali percobaan dengan jeda dua kali lipat mulai dari 500ms).
- **Circuit Breaker & Politeness Control**: Menghindari pemblokiran dengan circuit breaker per-domain (melewati domain setelah 3 kegagalan beruntun) serta pembatasan kecepatan politeness (jeda minimal 500ms per domain).
- **Interleaving Sources**: Pengacakan sumber berita secara deterministik untuk meratakan distribusi kategori pada setiap siklus sinkronisasi.

### 🔍 SQLite FTS5 & Local Search
- **Full-Text Search (FTS5)**: Pencarian cepat berbasis kata kunci di seluruh database lokal menggunakan modul virtual table FTS5 SQLite. Terpelihara secara real-time melalui pemicu (triggers) database (`INSERT`, `UPDATE`, `DELETE`).
- **Local Search (`/`)**: Saring berita pada kategori aktif secara instan langsung di layar utama terminal Anda.

### ⚙️ Settings TUI (Layar Pengaturan Interaktif)
Tekan tombol `c` untuk masuk ke panel pengaturan dinamis langsung di terminal:
- **Custom RSS Feeds**: Tambah RSS feed kustom Anda lengkap dengan Kategori dan Nama Sumber.
- **Google Alerts Search**: Tambahkan kata kunci pencarian sebagai sumber berita dinamis berbasis Google Alerts RSS.
- **Keywords Highlight**: Kelola kata kunci penting untuk ditandai dalam daftar berita.
- **Fetch Settings**: Ubah interval penarikan berita (saat aktif & idle) dan waktu jam aktif penarikan secara real-time.
- **System Actions**: Jalankan manual database cleanup, vacuum, serta penghapusan feed kustom.

### 📊 Insights Dashboard (Analisis Data Real-Time)
Tekan tombol `i` untuk memantau data analitik kesehatan sistem pengumpul berita Anda:
- **Top Keywords & Top Sources**: Statistik kata kunci dan sumber berita paling dominan.
- **News Volume & Rate**: Grafik laju penyerapan berita per 24 jam terakhir dan ukuran file database.
- **Feed Health**: Rasio keberhasilan vs kegagalan penarikan dari seluruh sumber berita.
- **Hourly Distribution**: Grafik pembagian frekuensi kedatangan berita berdasarkan waktu lokal.

### 🛡️ Fitur Stealth & Kenyamanan
- **Boss Mode (`b`)**: Sembunyikan daftar berita secara instan dengan layar terminal samaran (harmless command shell) jika ada orang mendekat.
- **Bell Alert (`\x07`)**: Bunyi bel terminal otomatis jika ada berita penting yang cocok dengan kata kunci sorotan Anda masuk.
- **Highlights Toggle (`h`)**: Filter cepat daftar berita hanya untuk menampilkan berita yang mengandung kata kunci sorotan.

---

## 🏛️ Arsitektur Sistem

### Visual Alur Data (Pure Rust)

```mermaid
graph TD
    subgraph UI_Layer [Terminal UI - Ratatui]
        A[View Manager]
        B[Theme Engine]
        C[Input Event Handler]
    end

    subgraph Logic_Layer [Core Engine - Rust/Tokio]
        D[App State Store]
        E[Async Background Fetcher]
        F[Async SQLite Connection Pool - r2d2]
    end

    subgraph DB_Layer [Storage Engine - SQLite WAL]
        G[Main News Table]
        H[FTS5 Virtual Table]
        I[Custom Sources Table]
    end

    J[Global RSS Sources] -->|Async Fetch| E
    E -->|Write Connection Pool| F
    F -->|Insert / Update| G
    G -->|SQL Triggers| H
    F -->|Query / FTS5 Match| D
    D -->|State Subscription| A
    B -->|Dynamic Styling| A
    C -->|Events / Actions| D
```

---

## 🛠️ Panduan Instalasi & DevOps

### 1. Prasyarat Sistem
- **Rust Toolchain** (v1.75+)
- **Git** (Diperlukan untuk kloning dan instalasi)
- **Debian/Ubuntu**: `pkg-config`, `libssl-dev`

---

### 2. Panduan Instalasi Linux (Debian/Ubuntu)

#### Cara A: Kloning Manual & Skrip Interaktif
```bash
git clone https://github.com/rivadmorin/Ultra-Fast-Millisecond-News-TUI-in-Rust.git
cd Ultra-Fast-Millisecond-News-TUI-in-Rust
./install.sh
```

#### Cara B: One-Line Installer (Instalasi Cepat)
Pemasangan otomatis dan setup dependensi dalam satu perintah:
```bash
curl -sSf https://raw.githubusercontent.com/rivadmorin/Ultra-Fast-Millisecond-News-TUI-in-Rust/master/install.sh | bash
```

#### Menjalankan Aplikasi
Gunakan launcher untuk langsung masuk ke aplikasi:
```bash
./run.sh
# Atau panggil langsung dari terminal jika PATH sudah dikonfigurasi
live_news_tui
```

#### Uninstaller Satu Perintah
```bash
# Via skrip lokal
./uninstall.sh

# Via One-Liner Curl
curl -sSf https://raw.githubusercontent.com/rivadmorin/Ultra-Fast-Millisecond-News-TUI-in-Rust/master/uninstall.sh | bash
```

---

### 2.5. Panduan Instalasi Termux (Android)

Karena aplikasi menggunakan enkripsi murni Rust (`rustls`) tanpa dependensi ke pustaka C OpenSSL sistem, aplikasi dapat dikompilasi secara langsung dan instan di dalam lingkungan Termux.

```bash
# 1. Update dan instal dependensi Termux
pkg update -y && pkg install -y git rust make clang binutils

# 2. Kloning repositori
git clone https://github.com/rivadmorin/Ultra-Fast-Millisecond-News-TUI-in-Rust.git
cd Ultra-Fast-Millisecond-News-TUI-in-Rust

# 3. Jalankan skrip instalasi otomatis
./install.sh
```

Pemasang akan mendeteksi lingkungan Termux secara otomatis dan menginstal biner ke `$PREFIX/bin/live_news_tui` (yang sudah terdaftar secara global di `PATH` Termux Anda). Jalankan `live_news_tui` langsung dari manapun.

---

### 3. Panduan Instalasi Windows (PowerShell)

#### Cara A: Kloning Manual & Skrip Interaktif
Buka PowerShell (Run as Administrator jika ingin memasang dependensi otomatis):
```powershell
git clone https://github.com/rivadmorin/Ultra-Fast-Millisecond-News-TUI-in-Rust.git
cd Ultra-Fast-Millisecond-News-TUI-in-Rust
Set-ExecutionPolicy Bypass -Scope Process -Force
.\install.ps1
```

#### Cara B: One-Line Installer (Instalasi Cepat)
Jalankan di jendela PowerShell:
```powershell
irm https://raw.githubusercontent.com/rivadmorin/Ultra-Fast-Millisecond-News-TUI-in-Rust/master/install.ps1 | iex
```

#### Menjalankan Aplikasi
Jalankan launcher atau klik ganda berkas `run.bat`:
```cmd
run.bat
```
Atau dari terminal:
```powershell
live_news_tui
```

#### Uninstaller Satu Perintah
```powershell
# Via skrip lokal
.\uninstall.ps1

# Via One-Liner PowerShell
irm https://raw.githubusercontent.com/rivadmorin/Ultra-Fast-Millisecond-News-TUI-in-Rust/master/uninstall.ps1 | iex
```

## 📡 Jaringan P2P & Arsitektur Terdesentralisasi (P2P Mesh Architecture)

Live News TUI mengadopsi protokol jaringan terdesentralisasi P2P tingkat lanjut berbasis **libp2p** untuk sinkronisasi artikel tanpa server terpusat (serverless) dan pembagian beban kerja secara dinamis.

### 🌟 Fitur & Mekanisme Jaringan P2P
1. **Dynamic mDNS Discovery (UDP 5353)**:
   Penemuan otomatis instansi (node) lain dalam satu jaringan lokal (LAN) tanpa konfigurasi manual. Menggunakan protokol Multicast DNS standar di port **UDP 5353** untuk menukar alamat multiaddress libp2p.
2. **Gossipsub Pub/Sub (TCP 8379)**:
   Mesin sinkronisasi data real-time berbasis topik `"live-news-sync"`. Setiap artikel yang berhasil ditarik oleh suatu node akan disiarkan ke seluruh node tetangga secara efisien menggunakan algoritma gossip.
3. **Pembagian Kerja Kooperatif (Cooperative Sharding)**:
   Mencegah duplikasi scraping dan pemborosan bandwidth. Sebelum menarik konten dari sumber RSS, node menghitung nilai hash URL feed dan mencocokkannya dengan daftar Peer ID aktif. Penarikan feed secara dinamis dibagikan hanya kepada satu node yang bertanggung jawab, lalu hasilnya disebarkan via Gossipsub ke seluruh node mesh.
4. **Dynamic Port Fallback**:
   Secara default, node libp2p mencoba mengikat (bind) ke port **TCP 8379**. Jika port tersebut telah terpakai oleh instansi lain pada mesin yang sama, sistem secara otomatis mundur ke port acak (ephemeral port `TCP 0`) untuk memastikan beberapa instansi lokal dapat berjalan berdampingan tanpa konflik.
5. **Keamanan & Penjinakan Loop (Loop Guard & Hardening)**:
   - **Deduplication Cache**: Cache memori mencatat hash 200 URL terakhir untuk mencegah penyiaran berulang-ulang yang dapat memicu loop Gossipsub.
   - **Bounded Message Channels**: Saluran Gossipsub dibatasi dengan antrean berkapasitas 100 pesan untuk mencegah banjir data (data flooding).
   - **Strict Connection Limits**: Membatasi jumlah koneksi aktif untuk menjaga stabilitas memori dan konsumsi CPU.
   - **Keep-Alive**: Menjaga stabilitas rute tabel DHT/Kademlia dan mencegah degradasi koneksi.
6. **Pengujian Koneksi Diagnostik (PING_TEST)**:
   Pengguna dapat mengirimkan ping Gossipsub tiruan melalui menu Pengaturan (`c`). Jika ping didengar oleh rekan di dalam mesh, data akan divalidasi dan dicatat untuk mengukur kesehatan koneksi dan latensi antar node.

### 🔒 Konfigurasi Firewall (UFW - Linux)
Jalankan perintah berikut untuk mengizinkan komunikasi port P2P masuk:
```bash
# Izinkan port sinkronisasi berita Gossipsub
sudo ufw allow 8379/tcp comment 'Live News TUI Gossipsub'

# Izinkan mDNS untuk peer discovery lokal
sudo ufw allow 5353/udp comment 'mDNS Peer Discovery'
```

---

## ⌨️ Navigasi & Pintasan Keyboard

| Tombol | Layar Utama | Layar Membaca (Reading) | Layar Pengaturan (Settings) | Layar Analitik (Insights) |
| :--- | :--- | :--- | :--- | :--- |
| `q` | Keluar aplikasi | Kembali ke layar utama | Kembali ke layar utama | Kembali ke layar utama |
| `Esc` | Bersihkan pencarian kueri | Kembali ke layar utama | Batal mengedit bidang | Kembali ke layar utama |
| `/` | **Local Search**: Saring daftar berita | - | - | - |
| `c` | Buka **Settings TUI** | - | Kembali ke layar utama | - |
| `i` | Buka **Insights Dashboard** | - | - | Kembali ke layar utama |
| `r` | Jalankan **Manual Fetch Cycle** (asinkron) | - | - | - |
| `b` | Aktifkan **Boss Mode** | - | - | - |
| `h` | Toggle **Sorotan Saja (Highlights Only)** | - | - | - |
| `m` | Tandai semua berita sebagai terbaca | - | - | - |
| `t` | Ganti Tema (Black, White, DeepBlue, Matrix) | - | Ganti Tema | - |
| `1` | Switch ke tab **Feed Utama** | Switch ke tab Feed Utama | Switch ke tab Feed Utama | Switch ke tab Feed Utama |
| `2` | Switch ke tab **Markets** (Stock/Crypto) | Switch ke tab Markets | Switch ke tab Markets | Switch ke tab Markets |
| `3` | Switch ke tab **AI Brief** (Ringkasan Intel) | Switch ke tab AI Brief | Switch ke tab AI Brief | Switch ke tab AI Brief |
| `o` | Cari berita di Google via Browser default | Cari berita di Google via Browser default | - | - |
| `Enter` | **Buka Berita**: masuk ke layar detail & tandai terbaca | - | Mulai edit / Simpan nilai | - |
| `j / k` | Navigasi turun/naik daftar berita | Gulir (Scroll) teks turun/naik | Navigasi antar opsi bidang | - |
| `h / l` | Navigasi antar tab kategori berita | - | Navigasi horizontal (kata kunci/feed kustom) | - |
| `?` | Tampilkan jendela Bantuan (Help overlay) | - | - | - |

---

## 📄 Lisensi
Proyek ini **100% Open Source & Gratis** selamanya.

---
*Built with ❤️ by Senior Rust Engineers for the global intelligence community.*
