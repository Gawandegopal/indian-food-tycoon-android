use serde::{Deserialize, Serialize};

/// Data-driven food definition: add a row to add an item (Phase 2 adds stations).
pub struct Food {
    pub name: &'static str,
    pub price: u64,
    pub cook_seconds: f32,
}
pub const VADA_PAV: Food = Food { name: "Vada Pav", price: 20, cook_seconds: 3.0 };

/// (role, hiring cost)
pub const STAFF: [(&str, u64); 2] = [("Cashier", 200), ("Helper", 350)];

pub const MAX_LEVEL: u32 = 8;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Upgrade { Speed, Carry, Stove, Price }

impl Upgrade {
    pub const ALL: [Upgrade; 4] = [Upgrade::Speed, Upgrade::Carry, Upgrade::Stove, Upgrade::Price];
    pub fn label(self) -> &'static str {
        match self { Self::Speed => "Speed", Self::Carry => "Carry", Self::Stove => "Stove", Self::Price => "Price" }
    }
    fn base_cost(self) -> u64 {
        match self { Self::Speed => 60, Self::Carry => 80, Self::Stove => 100, Self::Price => 150 }
    }
}

#[derive(bevy::prelude::Resource, Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(default)]
pub struct SaveData {
    pub version: u32,
    pub money: u64,
    pub served: u64,
    pub levels: [u32; 4],
    /// Hired staff, indexed like `STAFF`.
    pub hired: [bool; 2],
    /// Food and cash waiting in the stall, so closing the game loses nothing.
    pub raw: u32,
    pub ready: u32,
    pub cash_pile: u64,
    pub last_session: u64,
}

impl SaveData {
    pub fn level(&self, u: Upgrade) -> u32 { self.levels[u as usize] }
    pub fn cost(&self, u: Upgrade) -> Option<u64> {
        let l = self.level(u);
        (l < MAX_LEVEL).then(|| (u.base_cost() as f64 * 1.6f64.powi(l as i32)).round() as u64)
    }
    pub fn buy(&mut self, u: Upgrade) -> bool {
        match self.cost(u) {
            Some(c) if self.money >= c => {
                self.money -= c;
                self.levels[u as usize] += 1;
                true
            }
            _ => false,
        }
    }
    pub fn hire(&mut self, who: usize) -> bool {
        let cost = STAFF[who].1;
        if self.hired[who] || self.money < cost { return false; }
        self.money -= cost;
        self.hired[who] = true;
        true
    }
    pub fn move_speed(&self) -> f32 { 4.5 + 0.4 * self.level(Upgrade::Speed) as f32 }
    pub fn capacity(&self) -> u32 { 3 + self.level(Upgrade::Carry) }
    pub fn cook_seconds(&self) -> f32 { VADA_PAV.cook_seconds * 0.85f32.powi(self.level(Upgrade::Stove) as i32) }
    pub fn price(&self) -> u64 { VADA_PAV.price + 5 * self.level(Upgrade::Price) as u64 }
}
