#![no_std]
use soroban_sdk::{
    contract, contractimpl, contracttype, Address, Env, token
};

// Định nghĩa các key để lưu trữ dữ liệu trong Storage
#[contracttype]
#[derive(Clone)]
pub enum DataKey {
    Owner,              // Địa chỉ của chủ ví (Bố/Mẹ)
    Allowance(Address), // Hạn mức của từng thành viên
}

#[contracttype]
#[derive(Clone, Debug, PartialEq)]
pub struct AllowanceInfo {
    pub limit: i128,       // Hạn mức tối đa mỗi chu kỳ
    pub spent: i128,       // Số tiền đã tiêu trong chu kỳ hiện tại
    pub last_reset: u64,   // Timestamp của lần reset gần nhất (giây)
}

#[contract]
pub struct FamilySmartWallet;

#[contractimpl]
impl FamilySmartWallet {
    
    // 1. Khởi tạo ví với địa chỉ của Chủ ví (Bố/Mẹ)
    pub fn initialize(env: Env, owner: Address) {
        if env.storage().instance().has(&DataKey::Owner) {
            panic!("Vi da duoc khoi tao truoc do!");
        }
        env.storage().instance().set(&DataKey::Owner, &owner);
    }

    // 2. Bố/Mẹ thiết lập hoặc thay đổi hạn mức chi tiêu cho con
    pub fn set_allowance(env: Env, member: Address, limit: i128) {
        let owner: Address = env.storage().instance().get(&DataKey::Owner).unwrap();
        owner.require_auth();

        let allowance = AllowanceInfo {
            limit,
            spent: 0,
            last_reset: env.ledger().timestamp(),
        };
        
        env.storage().persistent().set(&DataKey::Allowance(member), &allowance);
    }

    // 3. Hàm rút tiền/tiêu tiền dành cho thành viên (Con cái)
    pub fn spend(env: Env, member: Address, token_address: Address, recipient: Address, amount: i128) {
        member.require_auth();

        let key = DataKey::Allowance(member.clone());
        if !env.storage().persistent().has(&key) {
            panic!("Tai khoan nay khong co quyen chi tieu tu vi!");
        }

        let mut allowance: AllowanceInfo = env.storage().persistent().get(&key).unwrap();
        let current_time = env.ledger().timestamp();
        
        if current_time >= allowance.last_reset + 86400 {
            allowance.spent = 0;
            allowance.last_reset = current_time;
        }

        if allowance.spent + amount > allowance.limit {
            panic!("Giao dich that bai: Vuot qua han muc chi tieu hang ngay!");
        }

        allowance.spent += amount;
        env.storage().persistent().set(&key, &allowance);

        let token_client = token::Client::new(&env, &token_address);
        token_client.transfer(&env.current_contract_address(), &recipient, &amount);
    }

    // 4. Tính năng phí trừu tượng (Fee Abstraction / Paymaster)
    pub fn execute_meta_tx(
        env: Env,
        member: Address,
        token_address: Address,
        recipient: Address,
        amount: i128,
        relayer: Address,
        fee_amount: i128,
    ) {
        member.require_auth(); 

        // Gọi logic spend nội bộ
        let key = DataKey::Allowance(member.clone());
        if !env.storage().persistent().has(&key) {
            panic!("Tai khoan nay khong co quyen chi tieu tu vi!");
        }

        let mut allowance: AllowanceInfo = env.storage().persistent().get(&key).unwrap();
        let current_time = env.ledger().timestamp();
        
        if current_time >= allowance.last_reset + 86400 {
            allowance.spent = 0;
            allowance.last_reset = current_time;
        }

        if allowance.spent + amount > allowance.limit {
            panic!("Vuot qua han muc chi tieu!");
        }

        allowance.spent += amount;
        env.storage().persistent().set(&key, &allowance);

        let token_client = token::Client::new(&env, &token_address);
        token_client.transfer(&env.current_contract_address(), &recipient, &amount);

        // Hoàn phí cho Relayer bằng chính đồng Token vừa tiêu
        if fee_amount > 0 {
            token_client.transfer(&env.current_contract_address(), &relayer, &fee_amount);
        }
    }

    // --- Các hàm Getter để Frontend kiểm tra dữ liệu ---
    pub fn get_owner(env: Env) -> Address {
        env.storage().instance().get(&DataKey::Owner).unwrap()
    }

    pub fn get_allowance(env: Env, member: Address) -> Option<AllowanceInfo> {
        env.storage().persistent().get(&DataKey::Allowance(member))
    }
}