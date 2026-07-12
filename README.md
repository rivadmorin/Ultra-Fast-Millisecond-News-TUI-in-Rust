# 🚀 Live News TUI: The Ultimate Terminal Intelligence Aggregator

**Live News TUI** adalah platform agregator berita berbasis Terminal User Interface (TUI) tingkat elit. Dirancang untuk kecepatan milidetik, privasi mutlak, dan estetika profesional kelas workstation. Aplikasi ini menggabungkan ketangguhan sistem **Rust** dengan fleksibilitas mesin scraping **Python (Scrapling)** dan kemampuan pencarian global **DuckDuckGo** untuk menghadirkan berita global secara stealth.

---

## ✨ Fitur Unggulan (Elite Features)

### 🕵️ Stealth Scraping Engine (Hybrid Architecture)
Ditenagai oleh library `Scrapling` di sisi Python yang diintegrasikan secara native melalui `PyO3`.
- **Anti-Bot Bypass**: Menembus proteksi Cloudflare (403/429) secara otomatis.
- **Stealthy Sessions**: Mensimulasikan sidik jari browser manusia asli.

### 🔍 Custom Global Search (DuckDuckGo Integration)
Bosan dengan sumber yang ada? Cari berita apapun di seluruh dunia secara real-time:
- **Global Search (`s`)**: Tekan `s` untuk melakukan pencarian kata kunci global menggunakan engine DuckDuckGo.
- **Instant Filtering**: Filter hasil pencarian secara instan langsung di terminal.

### 🌐 Cakupan Berita Masif (100+ Premium Sources)
- **🇮🇩 Indonesia Premium**: Detikcom, Kompas, Antara, CNN ID, CNBC ID, Tempo, Bisnis.com, Republika, Kumparan.
- **🌍 Geopolitik & World**: Reuters, BBC, NYT World, Al Jazeera, SCMP, The Guardian, DW, France 24.
- **💰 Finance & Global Economy**: Bloomberg, WSJ, Financial Times, The Economist, Investing.com, Forbes.
- **🔬 Tech, AI & Innovation**: Hacker News, TechCrunch, OpenAI, DeepMind, The Verge, Wired.
- **₿ Crypto & Web3**: CoinDesk, CoinTelegraph, Bitcoin Magazine, Decrypt, The Block.
- **🧪 Science & Health**: NASA, Nature, Science Daily, Healthline, WHO, LiveScience.

### ⚡ Performa Workstation Modern
- **Rust/Tokio Core**: Arsitektur asinkron untuk performa tanpa hambatan.
- **SQLite WAL Mode**: Database teroptimasi untuk manajemen ribuan artikel.
- **Sync Countdown**: Indikator hitung mundur real-time untuk sinkronisasi berita.

---

## 🏛️ Arsitektur Sistem

### Visual Alur Data (Hybrid Rust-Python)

```mermaid
graph TD
    subgraph UI_Layer [Terminal UI - Ratatui]
        A[View Manager]
        B[Theme Engine]
        C[Input Event Handler]
    end

    subgraph Logic_Layer [Core Engine - Rust/Tokio]
        D[App State Store]
        E[Background Fetcher]
        F[Async SQLite Manager]
    end

    subgraph Python_Bridge [Stealth Module - PyO3]
        G[Scrapling Fetcher]
        H[DuckDuckGo Search]
    end

    I[Global Sources] -->|Stealth Fetch| G
    H -->|Search Results| D
    G -->|Raw Bytes| E
    E -->|Write Transaction| F
    F -->|Indexed Query| D
    D -->|State Subscription| A
    B -->|Dynamic Styling| A
    C -->|Events / Actions| D
```

---

## 🛠️ Panduan Instalasi & DevOps

### 1. Prasyarat Sistem
- **Rust Toolchain** (v1.75+)
- **Python** (v3.10+)
- **Git** (Diperlukan untuk kloning dan instalasi)
- **Debian/Ubuntu**: `pkg-config`, `libssl-dev`
- **Python dependencies**: `scrapling`, `duckduckgo-search`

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
# Atau panggil langsung dari terminal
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

---

## ⌨️ Navigasi & Pintasan Keyboard

| Tombol | Aksi |
| :--- | :--- |
| `s` | **Global Search**: Cari topik berita apapun di dunia (via DDG) |
| `/` | **Local Search**: Filter berita di kategori yang sedang dibuka |
| `t` | **Theme**: Ganti tema (Black, White, DeepBlue, Matrix) |
| `o` | **Open**: Buka URL berita di Browser sistem default |
| `Enter` | **Read**: Baca detail artikel di terminal |
| `Esc / q` | **Back**: Kembali ke daftar berita atau keluar aplikasi |
| `h / l` | **Category**: Navigasi antar tab kategori |
| `j / k` | **Navigate**: Scroll daftar berita |
| `?` | **Help**: Tampilkan jendela bantuan |

---

## 📄 Lisensi
Proyek ini **100% Open Source & Gratis** selamanya.

---
*Built with ❤️ by Senior Rust Engineers for the global intelligence community.*
