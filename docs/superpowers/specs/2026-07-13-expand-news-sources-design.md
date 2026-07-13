# Design Specification: Expand News Sources

Dokumen spesifikasi ini menjelaskan rancangan untuk memperbanyak dan memperluas sumber berita (RSS feeds) pada aplikasi `live_news_tui` di Rust.

## 1. Latar Belakang & Tujuan
Pengguna membutuhkan informasi yang lebih lengkap dan terperinci mencakup:
* Keamanan demo (pengamanan demo).
* Jalur diblokir kepolisian dan rekayasa lalu lintas.
* Jalur rusak/terhambat/tidak bisa digunakan.
* Berita regional Indonesia (38 provinsi dan beberapa kota utama).
* Berita Kecerdasan Buatan (AI) & Teknologi.
* Geopolitik & Berita Internasional.
* Stabilitas pasar modal & Indeks Harga Saham Gabungan (IHSG).

Semua sumber baru ini akan ditambahkan secara statis ke dalam `src/sources.rs` menggunakan pola `FeedSource` yang sudah ada.

---

## 2. Rincian Sumber Berita Baru

### A. Demo & Lalu Lintas (Kategori: `Indonesia` / `Security`)
| Nama Sumber | URL Feed | Deskripsi |
|---|---|---|
| Google News - Pengamanan Demo | `https://news.google.com/rss/search?q=pengamanan+demo+polri&hl=id&gl=ID&ceid=ID:id` | Berita tentang pengamanan dan info aksi demo |
| Google News - Rekayasa Lintas | `https://news.google.com/rss/search?q=jalur+diblokir+OR+rekayasa+lalu+lintas+polri&hl=id&gl=ID&ceid=ID:id` | Penutupan jalur dan rekayasa jalan oleh polisi |
| Google News - Jalur Terhambat | `https://news.google.com/rss/search?q=jalan+ditutup+OR+jalur+terputus+OR+jalan+longsor+OR+banjir+jalan&hl=id&gl=ID&ceid=ID:id` | Kondisi fisik jalan terhambat / rusak / bencana |

### B. Finansial & IHSG (Kategori: `Finance`)
| Nama Sumber | URL Feed | Deskripsi |
|---|---|---|
| Google News - IHSG Saham | `https://news.google.com/rss/search?q=ihsg+hari+ini+OR+pergerakan+ihsg+OR+indeks+harga+saham+gabungan&hl=id&gl=ID&ceid=ID:id` | Kondisi real-time IHSG Indonesia |
| Google News - Stabilitas Pasar | `https://news.google.com/rss/search?q=stabilitas+pasar+saham+OR+stabilitas+pasar+modal+indonesia&hl=id&gl=ID&ceid=ID:id` | Stabilitas makro ekonomi dan pasar saham |
| CNBC Indonesia - Market | `https://www.cnbcindonesia.com/market/rss` | Feed berita pasar keuangan dari CNBC |

### C. AI & Teknologi (Kategori: `AI` & `Tech`)
| Nama Sumber | URL Feed | Deskripsi |
|---|---|---|
| Google News - AI Indonesia | `https://news.google.com/rss/search?q=kecerdasan+buatan+OR+artificial+intelligence+indonesia&hl=id&gl=ID&ceid=ID:id` | Perkembangan kecerdasan buatan lokal |
| Wired - AI | `https://www.wired.com/feed/tag/ai/latest/rss` | Berita AI internasional terbaru |
| Tech in Asia Indonesia | `https://id.techinasia.com/feed` | Berita tech startup dan industri digital Indonesia |

### D. Geopolitik & Internasional (Kategori: `Geopolitics` & `World`)
| Nama Sumber | URL Feed | Deskripsi |
|---|---|---|
| Google News - Geopolitik | `https://news.google.com/rss/search?q=geopolitik+indonesia+OR+geopolitics+global&hl=id&gl=ID&ceid=ID:id` | Dinamika geopolitik domestik & dunia |
| Google News - Internasional | `https://news.google.com/rss/search?q=berita+internasional+OR+kabar+dunia&hl=id&gl=ID&ceid=ID:id` | Berita internasional umum |

### E. Regional Indonesia (Kategori: `Indonesia`)
Menambahkan feed pencarian Google News khusus untuk 38 provinsi di Indonesia:
1. **Aceh**: `https://news.google.com/rss/search?q=berita+aceh&hl=id&gl=ID&ceid=ID:id`
2. **Sumatera Utara**: `https://news.google.com/rss/search?q=berita+sumatera+utara&hl=id&gl=ID&ceid=ID:id`
3. **Sumatera Barat**: `https://news.google.com/rss/search?q=berita+sumatera+barat&hl=id&gl=ID&ceid=ID:id`
4. **Riau**: `https://news.google.com/rss/search?q=berita+riau&hl=id&gl=ID&ceid=ID:id`
5. **Kepulauan Riau**: `https://news.google.com/rss/search?q=berita+kepulauan+riau&hl=id&gl=ID&ceid=ID:id`
6. **Jambi**: `https://news.google.com/rss/search?q=berita+jambi&hl=id&gl=ID&ceid=ID:id`
7. **Bengkulu**: `https://news.google.com/rss/search?q=berita+bengkulu&hl=id&gl=ID&ceid=ID:id`
8. **Sumatera Selatan**: `https://news.google.com/rss/search?q=berita+sumatera+selatan&hl=id&gl=ID&ceid=ID:id`
9. **Kepulauan Bangka Belitung**: `https://news.google.com/rss/search?q=berita+bangka+belitung&hl=id&gl=ID&ceid=ID:id`
10. **Lampung**: `https://news.google.com/rss/search?q=berita+lampung&hl=id&gl=ID&ceid=ID:id`
11. **Banten**: `https://news.google.com/rss/search?q=berita+banten&hl=id&gl=ID&ceid=ID:id`
12. **DKI Jakarta**: `https://news.google.com/rss/search?q=berita+jakarta&hl=id&gl=ID&ceid=ID:id`
13. **Jawa Barat**: `https://news.google.com/rss/search?q=berita+jawa+barat&hl=id&gl=ID&ceid=ID:id`
14. **Jawa Tengah**: `https://news.google.com/rss/search?q=berita+jawa+tengah&hl=id&gl=ID&ceid=ID:id`
15. **DI Yogyakarta**: `https://news.google.com/rss/search?q=berita+yogyakarta&hl=id&gl=ID&ceid=ID:id`
16. **Jawa Timur**: `https://news.google.com/rss/search?q=berita+jawa+timur&hl=id&gl=ID&ceid=ID:id`
17. **Bali**: `https://news.google.com/rss/search?q=berita+bali&hl=id&gl=ID&ceid=ID:id`
18. **Nusa Tenggara Barat**: `https://news.google.com/rss/search?q=berita+nusa+tenggara+barat&hl=id&gl=ID&ceid=ID:id`
19. **Nusa Tenggara Timur**: `https://news.google.com/rss/search?q=berita+nusa+tenggara+timur&hl=id&gl=ID&ceid=ID:id`
20. **Kalimantan Barat**: `https://news.google.com/rss/search?q=berita+kalimantan+barat&hl=id&gl=ID&ceid=ID:id`
21. **Kalimantan Tengah**: `https://news.google.com/rss/search?q=berita+kalimantan+tengah&hl=id&gl=ID&ceid=ID:id`
22. **Kalimantan Selatan**: `https://news.google.com/rss/search?q=berita+kalimantan+selatan&hl=id&gl=ID&ceid=ID:id`
23. **Kalimantan Timur**: `https://news.google.com/rss/search?q=berita+kalimantan+timur&hl=id&gl=ID&ceid=ID:id`
24. **Kalimantan Utara**: `https://news.google.com/rss/search?q=berita+kalimantan+utara&hl=id&gl=ID&ceid=ID:id`
25. **Sulawesi Utara**: `https://news.google.com/rss/search?q=berita+sulawesi+utara&hl=id&gl=ID&ceid=ID:id`
26. **Gorontalo**: `https://news.google.com/rss/search?q=berita+gorontalo&hl=id&gl=ID&ceid=ID:id`
27. **Sulawesi Tengah**: `https://news.google.com/rss/search?q=berita+sulawesi+tengah&hl=id&gl=ID&ceid=ID:id`
28. **Sulawesi Barat**: `https://news.google.com/rss/search?q=berita+sulawesi+barat&hl=id&gl=ID&ceid=ID:id`
29. **Sulawesi Selatan**: `https://news.google.com/rss/search?q=berita+sulawesi+selatan&hl=id&gl=ID&ceid=ID:id`
30. **Sulawesi Tenggara**: `https://news.google.com/rss/search?q=berita+sulawesi+tenggara&hl=id&gl=ID&ceid=ID:id`
31. **Maluku**: `https://news.google.com/rss/search?q=berita+maluku&hl=id&gl=ID&ceid=ID:id`
32. **Maluku Utara**: `https://news.google.com/rss/search?q=berita+maluku+utara&hl=id&gl=ID&ceid=ID:id`
33. **Papua Barat**: `https://news.google.com/rss/search?q=berita+papua+barat&hl=id&gl=ID&ceid=ID:id`
34. **Papua**: `https://news.google.com/rss/search?q=berita+papua&hl=id&gl=ID&ceid=ID:id`
35. **Papua Tengah**: `https://news.google.com/rss/search?q=berita+papua+tengah&hl=id&gl=ID&ceid=ID:id`
36. **Papua Pegunungan**: `https://news.google.com/rss/search?q=berita+papua+pegunungan&hl=id&gl=ID&ceid=ID:id`
37. **Papua Selatan**: `https://news.google.com/rss/search?q=berita+papua+selatan&hl=id&gl=ID&ceid=ID:id`
38. **Papua Barat Daya**: `https://news.google.com/rss/search?q=berita+papua+barat+daya&hl=id&gl=ID&ceid=ID:id`

Dan kota-kota besar tambahan:
* **Surabaya**: `https://news.google.com/rss/search?q=berita+surabaya&hl=id&gl=ID&ceid=ID:id`
* **Bandung**: `https://news.google.com/rss/search?q=berita+bandung&hl=id&gl=ID&ceid=ID:id`
* **Medan**: `https://news.google.com/rss/search?q=berita+medan&hl=id&gl=ID&ceid=ID:id`
* **Makassar**: `https://news.google.com/rss/search?q=berita+makassar&hl=id&gl=ID&ceid=ID:id`
* **Semarang**: `https://news.google.com/rss/search?q=berita+semarang&hl=id&gl=ID&ceid=ID:id`

---

## 3. Rencana Implementasi & Pengujian

### Langkah 1: Modifikasi `src/sources.rs`
Menyisipkan entri-entri `FeedSource` di atas ke bagian kategori yang relevan di dalam fungsi `get_sources()`.

### Langkah 2: Script Verifikasi Lokal (`scratch/verify_feeds.js`)
Kita akan menulis script Node.js sederhana di folder `scratch/verify_feeds.js`. 
Pengguna dapat menjalankan script ini di terminal lokal mereka dengan perintah:
```bash
node scratch/verify_feeds.js
```
Script akan memeriksa status HTTP response dari masing-masing URL feed baru dan mencetak status keberhasilan/kegagalan.

### Langkah 3: Uji Coba Rust (`cargo test`)
Menjalankan suite testing internal Rust untuk memastikan tidak ada kesalahan kompilasi atau inkonsistensi kategori di `sources.rs`.
