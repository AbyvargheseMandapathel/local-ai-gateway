pub enum VaultState {
    Locked,
    Unlocked,
}

pub struct Vault {
    pub state: VaultState,
}

impl Vault {
    pub fn new() -> Self {
        Self {
            state: VaultState::Locked,
        }
    }
}
