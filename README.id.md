# ketuk

Lihat siapa yang mengetuk server dan respons yang mereka terima. ketuk membaca log Common dan Combined nginx atau Apache serta JSON Caddy. Laporan hanya berisi hitungan dan label tetap. Pesan kesalahan tidak menampilkan nama berkas, IP, jalur permintaan, perujuk, atau nama agen mentah.

[English](README.md) · [Tabel](examples/table.txt) · [SVG](examples/flow.svg) · [HTML](examples/flow.html) · [JSON](examples/flows.json)

## Coba dengan data sintetis

Gunakan Rust edisi 2021, minimal 1.83.0, dan gzip. Jalankan dari folder proyek di Linux.

```sh
cargo build --release --locked
export PATH="$PWD/target/release:$PATH"
demo=$(mktemp -d)
ketuk examples/access.log --svg "$demo/out.svg" --html "$demo/out.html"
gzip -c examples/access.log > "$demo/access.log.1.gz"
zcat "$demo/access.log.1.gz" | ketuk - --json
ketuk --since 7d --assets "$demo"/access.log.*.gz
```

Contoh menghasilkan 14 permintaan. Tujuh dilayani, dua dialihkan, lima ditolak. HTML dan SVG bekerja tanpa internet dan mengikuti preferensi pengurangan gerakan. Gunakan nama berkas baru untuk laporan.

## Batasan

- Setiap permintaan dihitung. Jumlah orang tidak diketahui. Bot bisa menyamar dengan nama peramban. Mesin pencari dan perayap AI yang dikenali masuk crawler. Agen tak dikenal dan log Common tanpa agen masuk tool kecuali terindikasi pemindaian. Jalur mencurigakan, nama pemindai, dan metode selain GET atau HEAD masuk scanner, termasuk kiriman formulir biasa.
- Served mencakup 2xx dan 304. Redirected mencakup 3xx lainnya. Sisanya masuk refused, termasuk kesalahan server.
- Berkas yang tumpang tindih terhitung ganda. Aset statis dilewati kecuali memakai `--assets` atau jalurnya mencurigakan. Tanpa `--since`, semua tanggal masuk. Satuan d, h, m berarti hari, jam, menit hingga sekarang. Contoh bertanggal bisa menghasilkan nol.
- Caddy perlu waktu Unix numerik dalam detik, metode, dan URI. Baris rusak, UTF-8 tidak valid, atau baris di atas 64 KiB dihitung sebagai malformed. Berkas tak terbaca atau gzip rusak menghentikan proses.

Satu pengukuran satu juta salinan baris pertama log sintetis memerlukan **1,87 detik dengan memori puncak 2.188 KiB** pada Linux x86_64, Intel Core i5-10500H, RAM 7,6 GiB, Rust 1.99.1. Jalankan `sh examples/bench.sh` setelah kompilasi dengan GNU time dan awk. Pembuatan data tidak ikut diukur.

MIT. Built by MaximaLabs, an Independent AI-Driven Research Lab
