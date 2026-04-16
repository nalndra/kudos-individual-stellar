#![no_std]

use soroban_sdk::{
    contract, contractimpl, contracttype, symbol_short,
    Env, String, Vec, Symbol, Address
};

// Key storage
const KUDOS_DATA: Symbol = symbol_short!("KUDOS");

// Struct Kudos
#[contracttype]
#[derive(Clone)]
pub struct Kudos {
    pub from: Address,
    pub to: Address,
    pub message: String,
}

// Declare contract
#[contract]
pub struct KudosContract;

// Implementasi
#[contractimpl]
impl KudosContract {

    // Ambil semua kudos
    pub fn get_all_kudos(env: Env) -> Vec<Kudos> {
        env.storage()
            .instance()
            .get(&KUDOS_DATA)
            .unwrap_or(Vec::new(&env))
    }

    // Kasih kudos ke user lain
    pub fn give_kudos(env: Env, to: Address, message: String) -> String {
        let from = env.invoker(); // siapa yang ngirim

        let mut kudos_list: Vec<Kudos> = env.storage()
            .instance()
            .get(&KUDOS_DATA)
            .unwrap_or(Vec::new(&env));

        let kudos = Kudos {
            from,
            to,
            message,
        };

        kudos_list.push_back(kudos);

        env.storage().instance().set(&KUDOS_DATA, &kudos_list);

        String::from_str(&env, "Kudos berhasil dikirim")
    }

    // Ambil kudos untuk user tertentu
    pub fn get_kudos_for_user(env: Env, user: Address) -> Vec<Kudos> {
        let kudos_list: Vec<Kudos> = env.storage()
            .instance()
            .get(&KUDOS_DATA)
            .unwrap_or(Vec::new(&env));

        let mut result = Vec::new(&env);

        for i in 0..kudos_list.len() {
            let k = kudos_list.get(i).unwrap();
            if k.to == user {
                result.push_back(k);
            }
        }

        result
    }

    // Hitung total kudos (reputasi)
    pub fn get_score(env: Env, user: Address) -> u32 {
        let kudos_list: Vec<Kudos> = env.storage()
            .instance()
            .get(&KUDOS_DATA)
            .unwrap_or(Vec::new(&env));

        let mut count: u32 = 0;

        for i in 0..kudos_list.len() {
            if kudos_list.get(i).unwrap().to == user {
                count += 1;
            }
        }

        count
    }
}

mod test;