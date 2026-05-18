Stellar Endorsement Escrow DApp
Stellar Endorsement Escrow - Platform Pembayaran Web3 Aman untuk Brand dan Content Creator.

Project Description
Stellar Endorsement Escrow DApp adalah solusi smart contract terdesentralisasi yang dibangun di jaringan Stellar menggunakan Soroban SDK. Platform ini memecahkan masalah kepercayaan (trust issues) antara pihak Brand dan Content Creator (KOL) dalam transaksi kerja sama endorsement atau paid promote.

Aplikasi ini bertindak sebagai pihak ketiga yang netral (Escrow/Rekening Bersama). Brand akan mengunci dana pembayaran ke dalam smart contract sebelum Creator mulai bekerja. Setelah Creator mengunggah konten (seperti di TikTok atau Instagram) dan disetujui oleh Brand, smart contract akan secara otomatis mencairkan dana tersebut langsung ke dompet digital Creator. Tidak ada lagi keterlambatan pembayaran dari agensi atau kreator yang kabur setelah dibayar!

Project Vision
Visi kami adalah menciptakan ekosistem creator economy yang adil, transparan, dan otomatis dengan:

Menghilangkan Perantara: Memangkas biaya agensi pihak ketiga menggunakan teknologi otomatisasi smart contract.

Jaminan Pembayaran (Anti-Ghosting): Memberikan rasa aman bagi kreator independen dengan sistem dana yang dikunci di awal (Locked Value).

Transparansi Kerja Sama: Rekam jejak campaign, bukti konten, dan riwayat pembayaran yang tercatat permanen di blockchain.

Key Features
1. Campaign Creation & Fund Locking (Brand)
Brand dapat membuat campaign kerja sama baru dengan memasukkan dompet tujuan (Creator) dan nominal bayaran.

Dana (kripto atau stablecoin seperti USDC) ditarik dari dompet Brand dan dikunci dengan aman di dalam smart contract.

Status campaign berubah menjadi Locked.

2. Content Submission (Creator)
Setelah video/foto di-posting, Creator menyetorkan bukti berupa URL/Link konten ke dalam aplikasi.

Sistem memvalidasi bahwa hanya dompet Creator yang ditunjuk yang bisa melakukan konfirmasi ini.

Status campaign berubah menjadi Submitted.

3. Approval & Automated Payout (Brand)
Brand meninjau hasil konten melalui link yang disetorkan.

Jika sesuai kesepakatan, Brand mengeklik persetujuan (Approve).

Smart contract secara otomatis dan instan mencairkan dana yang terkunci ke dompet Creator tanpa penundaan.

Status campaign berubah menjadi Completed.

Contract Details
Contract Address: CBLU4IUASQ4WUMOXBFLZRSBBLILGOH33GS4LUPKFBCCCMJCDQNMF7G2M

Future Scope
Time-Lock / Auto-Refund: Jika kreator tidak mengunggah konten dalam batas waktu yang disepakati (misal: 7 hari), dana akan otomatis dikembalikan ke dompet Brand.

Milestone Payments: Pembayaran bertahap untuk campaign berskala besar (misal: DP 50% di awal, pelunasan 50% setelah konten tayang).

Dispute Resolution: Integrasi dengan DAO/Arbitrase pihak ketiga jika terjadi perselisihan (kreator merasa sudah posting, tapi Brand menolak membayar).

Portfolio Identity: Mengeluarkan Soulbound Token (SBT) NFT sebagai sertifikat atau ulasan reputasi bagi Creator setelah campaign selesai.

Technical Requirements
Soroban SDK

Rust programming language

Stellar blockchain network

Freighter Wallet (untuk testing akun Brand & Creator)

Getting Started
Deploy smart contract ini ke jaringan Soroban Stellar Testnet dan berinteraksilah menggunakan tiga fungsi utama berikut:

create_campaign(env, brand_address, creator_address, amount, token_address)

submit_content(env, campaign_id, creator_address, content_url)

approve_and_pay(env, campaign_id, brand_address)

Stellar Endorsement Escrow - Trustless, Instant, and Fair Payments for the Creator Economy.

Nah, dengan README di atas, Kodingan dan Dokumentasinya sekarang sudah 100% cocok (match) dan fokus pada sistem Endorsement Content Creator! Semangat deploy-nya ya!