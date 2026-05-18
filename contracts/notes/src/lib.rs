#![no_std]
// Kita tambahkan 'Address' untuk mengenali public key/wallet address di blockchain
use soroban_sdk::{contract, contractimpl, contracttype, symbol_short, Address, Env, String, Symbol, Vec};

// 1. Definisikan status dari projek endorsement
#[contracttype]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CampaignStatus {
    Locked = 0,     // Brand sudah mengunci dana di dalam contract
    Submitted = 1,  // Creator sudah setor link konten untuk ditinjau
    Completed = 2,  // Brand setuju, dana sudah cair ke dompet creator
}

// 2. Struktur data untuk menyimpan detail Campaign Endorsement (menggantikan Note)
#[contracttype]
#[derive(Clone, Debug)]
pub struct Campaign {
    id: u64,
    brand: Address,         // Alamat dompet pihak brand
    creator: Address,       // Alamat dompet content creator
    amount: i128,           // Jumlah bayaran (Soroban menggunakan i128 untuk nominal saldo)
    token_address: Address, // Jenis token yang dipakai (misal: contract ID milik USDC/XLM)
    status: CampaignStatus,
    content_link: String,   // Bukti link postingan (TikTok/Instagram) setelah di-upload
}

const CAMPAIGN_DATA: Symbol = symbol_short!("CAMP_DATA");

#[contract]
pub struct EndorsementContract;

#[contractimpl]
impl EndorsementContract {

    // Fungsi untuk melihat semua daftar campaign yang sedang berjalan
    pub fn get_campaigns(env: Env) -> Vec<Campaign> {
        return env.storage().instance().get(&CAMPAIGN_DATA).unwrap_or(Vec::new(&env));
    }

    // FUNGSI 1: Brand membuat campaign baru sekaligus MENGUNCI DANA ke dalam contract
    pub fn create_campaign(
        env: Env, 
        brand: Address, 
        creator: Address, 
        amount: i128, 
        token_address: Address
    ) -> String {
        // FITUR KEAMANAN: Memastikan transaksi ini benar-benar ditandatangani oleh si pemilik dompet Brand
        brand.require_auth();

        // Panggil token client bawaan Soroban untuk menarik dana dari Brand masuk ke contract ini
        let token_client = soroban_sdk::token::Client::new(&env, &token_address);
        token_client.transfer(&brand, &env.current_contract_address(), &amount);

        let mut campaigns: Vec<Campaign> = env.storage().instance().get(&CAMPAIGN_DATA).unwrap_or(Vec::new(&env));
        
        let new_campaign = Campaign {
            id: env.prng().gen::<u64>(),
            brand: brand,
            creator: creator,
            amount: amount,
            token_address: token_address,
            status: CampaignStatus::Locked,
            content_link: String::from_str(&env, ""), // Awalnya kosong
        };
        
        campaigns.push_back(new_campaign);
        env.storage().instance().set(&CAMPAIGN_DATA, &campaigns);
        
        return String::from_str(&env, "Campaign berhasil dibuat & dana aman dikunci di escrow!");
    }

    // FUNGSI 2: Creator menyetorkan link hasil konten sebagai bukti kerja
    pub fn submit_content(env: Env, id: u64, creator: Address, content_link: String) -> String {
        // FITUR KEAMANAN: Memastikan yang menyetor kodingan beneran si Creator
        creator.require_auth();

        let mut campaigns: Vec<Campaign> = env.storage().instance().get(&CAMPAIGN_DATA).unwrap_or(Vec::new(&env));

        for i in 0..campaigns.len() {
            let mut campaign = campaigns.get(i).unwrap();
            
            if campaign.id == id {
                // Validasi: Cek apakah dompet yang memanggil ini adalah creator yang ditunjuk di campaign ini
                if campaign.creator != creator {
                    return String::from_str(&env, "Error: Kamu bukan creator resmi projek ini");
                }
                
                // Update data konten dan naikkan statusnya
                campaign.content_link = content_link;
                campaign.status = CampaignStatus::Submitted;

                // Di Soroban, update vector dilakukan dengan method .set() yang mengembalikan objek baru
                campaigns.set(i, campaign);
                env.storage().instance().set(&CAMPAIGN_DATA, &campaigns);
                
                return String::from_str(&env, "Konten berhasil disetor! Menunggu persetujuan Brand.");
            }
        }

        return String::from_str(&env, "Campaign tidak ditemukan");
    }

    // FUNGSI 3: Brand melakukan review. Jika oke, dana otomatis CAIR ke Creator
    pub fn approve_and_pay(env: Env, id: u64, brand: Address) -> String {
        brand.require_auth();

        let mut campaigns: Vec<Campaign> = env.storage().instance().get(&CAMPAIGN_DATA).unwrap_or(Vec::new(&env));

        for i in 0..campaigns.len() {
            let mut campaign = campaigns.get(i).unwrap();
            
            if campaign.id == id {
                if campaign.brand != brand {
                    return String::from_str(&env, "Error: Kamu bukan pemilik dana campaign ini");
                }
                
                if campaign.status != CampaignStatus::Submitted {
                    return String::from_str(&env, "Error: Creator belum menyetorkan bukti konten");
                }

                // TRANSFER UTAMA: Cairkan dana dari dalam contract langsung ke dompet Creator
                let token_client = soroban_sdk::token::Client::new(&env, &campaign.token_address);
                token_client.transfer(&env.current_contract_address(), &campaign.creator, &campaign.amount);

                // Tandai campaign telah selesai
                campaign.status = CampaignStatus::Completed;

                campaigns.set(i, campaign);
                env.storage().instance().set(&CAMPAIGN_DATA, &campaigns);
                
                return String::from_str(&env, "Selesai! Pembayaran sukses ditransfer otomatis ke Creator.");
            }
        }

        return String::from_str(&env, "Campaign tidak ditemukan");
    }
}