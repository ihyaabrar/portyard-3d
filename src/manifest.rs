use bevy::prelude::*;
use serde::Serialize;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CargoCategory {
    Container,
    Pallet,
    OilDrum,
    LiquidBulk,
}

#[derive(Clone, Debug, Serialize)]
pub struct CargoManifestItem {
    pub code: String,
    pub cargo_name: String,
    pub category: CargoCategory,
    pub weight_kg: u32,
    pub origin: String,
    pub destination: String,
    pub current_holder: String,
    pub arrived_time: String,
    pub updated_time: String,
    pub status: String,
}

#[derive(Resource, Default)]
pub struct ManifestRegistry {
    pub items: Vec<CargoManifestItem>,
    pub next_cnt_id: u32,
    pub next_plt_id: u32,
    pub next_oil_id: u32,
    pub next_blk_id: u32,
}

const MAX_LEDGER_ITEMS: usize = 80;

pub fn format_sim_time(sim_seconds: f32) -> String {
    let secs = sim_seconds.max(0.0) as u32;
    format!("{:02}:{:02}", secs / 60, secs % 60)
}

fn catalog_name_and_weight(category: CargoCategory, seq: u32) -> (&'static str, u32) {
    match category {
        CargoCategory::Container => {
            const LIST: [(&str, u32); 6] = [
                ("Marine Electronics 20ft", 18_400),
                ("Industrial CNC Machinery", 24_200),
                ("Automotive Assembly Kits", 19_800),
                ("Solar Inverter Modules", 16_500),
                ("Export Textile Bales", 14_900),
                ("Medical Cold Equipment", 15_600),
            ];
            LIST[(seq as usize) % LIST.len()]
        }
        CargoCategory::Pallet => {
            const LIST: [(&str, u32); 6] = [
                ("Precision Servo Motors", 1_420),
                ("Export Timber Crates", 1_680),
                ("Hydraulic Valve Kits", 1_290),
                ("Cold-Chain Seafood", 1_150),
                ("Steel Fastener Boxes", 1_840),
                ("Power Grid Switchgear", 1_560),
            ];
            LIST[(seq as usize) % LIST.len()]
        }
        CargoCategory::OilDrum => {
            const LIST: [(&str, u32); 4] = [
                ("Refined Diesel 200L Drums", 840),
                ("Marine Turbine Oil Drums", 820),
                ("Synthetic Hydraulic Oil", 790),
                ("Industrial Lubricant Drums", 860),
            ];
            LIST[(seq as usize) % LIST.len()]
        }
        CargoCategory::LiquidBulk => {
            const LIST: [(&str, u32); 3] = [
                ("Ultra-Low Sulfur Diesel", 28_500),
                ("Marine Gas Oil (MGO)", 31_000),
                ("Industrial Base Oil Bulk", 26_800),
            ];
            LIST[(seq as usize) % LIST.len()]
        }
    }
}

impl ManifestRegistry {
    pub fn register_item(
        &mut self,
        category: CargoCategory,
        origin: impl Into<String>,
        destination: impl Into<String>,
        current_holder: impl Into<String>,
        status: impl Into<String>,
        sim_seconds: f32,
    ) -> String {
        let (prefix, seq) = match category {
            CargoCategory::Container => {
                self.next_cnt_id += 1;
                ("CNT", self.next_cnt_id)
            }
            CargoCategory::Pallet => {
                self.next_plt_id += 1;
                ("PLT", self.next_plt_id)
            }
            CargoCategory::OilDrum => {
                self.next_oil_id += 1;
                ("OIL", self.next_oil_id)
            }
            CargoCategory::LiquidBulk => {
                self.next_blk_id += 1;
                ("BLK", self.next_blk_id)
            }
        };

        let code = format!("{}-{:03}", prefix, seq);
        let (name, weight_kg) = catalog_name_and_weight(category, seq);
        let ts = format_sim_time(sim_seconds);

        self.items.insert(
            0,
            CargoManifestItem {
                code: code.clone(),
                cargo_name: name.into(),
                category,
                weight_kg,
                origin: origin.into(),
                destination: destination.into(),
                current_holder: current_holder.into(),
                arrived_time: ts.clone(),
                updated_time: ts,
                status: status.into(),
            },
        );

        // Keep ledger bounded; evict oldest first but keep rack-stored pallets,
        // which stay live until dispatched
        while self.items.len() > MAX_LEDGER_ITEMS {
            match self
                .items
                .iter()
                .rposition(|i| !i.current_holder.starts_with("RACK "))
            {
                Some(pos) => {
                    self.items.remove(pos);
                }
                None => {
                    self.items.pop();
                }
            }
        }
        code
    }

    pub fn update_item(
        &mut self,
        code: &str,
        new_holder: &str,
        new_destination: Option<&str>,
        new_status: &str,
        sim_seconds: f32,
    ) {
        if let Some(item) = self.items.iter_mut().find(|i| i.code == code) {
            item.current_holder = new_holder.into();
            if let Some(dest) = new_destination {
                item.destination = dest.into();
            }
            item.status = new_status.into();
            item.updated_time = format_sim_time(sim_seconds);
        }
    }

    pub fn items_for_holder(&self, holder: &str) -> Vec<CargoManifestItem> {
        self.items
            .iter()
            .filter(|i| i.current_holder == holder)
            .take(8)
            .cloned()
            .collect()
    }

    /// Oldest item currently held by `holder` (the ledger is newest-first).
    pub fn oldest_code_for_holder(&self, holder: &str, category: CargoCategory) -> Option<String> {
        self.items
            .iter()
            .rev()
            .find(|i| i.current_holder == holder && i.category == category)
            .map(|i| i.code.clone())
    }

    pub fn find_by_code(&self, code: &str) -> Option<CargoManifestItem> {
        self.items.iter().find(|i| i.code == code).cloned()
    }

    pub fn recent_items(&self, limit: usize) -> Vec<CargoManifestItem> {
        self.items.iter().take(limit).cloned().collect()
    }

    /// Drops every row. The id counters keep running: cargo still aboard the ship, cranes or
    /// yard traffic keeps its old code, and a restarted sequence would hand that code out again.
    pub fn clear(&mut self) {
        self.items.clear();
    }

    /// Removes the row of cargo that left the simulation without being delivered.
    pub fn remove_item(&mut self, code: &str) {
        self.items.retain(|i| i.code != code);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manifest_tracks_lifecycle_and_holder_queries() {
        let mut reg = ManifestRegistry::default();
        let code = reg.register_item(
            CargoCategory::OilDrum,
            "OIL-TERMINAL",
            "TRAIN-01",
            "TANKER-01",
            "Loaded on Tanker",
            12.0,
        );
        assert_eq!(code, "OIL-001");
        assert_eq!(reg.items_for_holder("TANKER-01").len(), 1);

        reg.update_item(&code, "TRAIN-01", None, "Loaded on Freight Train", 45.0);
        assert_eq!(reg.items_for_holder("TANKER-01").len(), 0);
        let item = reg.find_by_code(&code).expect("item should exist");
        assert_eq!(item.updated_time, "00:45");
        assert_eq!(item.current_holder, "TRAIN-01");
    }

    #[test]
    fn oldest_for_holder_returns_first_registered() {
        let mut reg = ManifestRegistry::default();
        let first = reg.register_item(CargoCategory::Container, "A", "B", "QUAY YARD", "s", 0.0);
        reg.register_item(CargoCategory::Container, "A", "B", "QUAY YARD", "s", 1.0);
        reg.register_item(CargoCategory::Pallet, "A", "B", "QUAY YARD", "s", 2.0);
        assert_eq!(reg.oldest_code_for_holder("QUAY YARD", CargoCategory::Container), Some(first));
        assert_eq!(reg.oldest_code_for_holder("NOWHERE", CargoCategory::Container), None);
    }

    #[test]
    fn liquid_bulk_has_its_own_sequence() {
        let mut reg = ManifestRegistry::default();
        reg.register_item(CargoCategory::OilDrum, "A", "B", "X", "s", 0.0);
        let blk = reg.register_item(CargoCategory::LiquidBulk, "A", "B", "X", "s", 0.0);
        assert_eq!(blk, "BLK-001");
    }

    #[test]
    fn eviction_keeps_rack_stored_items() {
        let mut reg = ManifestRegistry::default();
        let stored = reg.register_item(CargoCategory::Pallet, "A", "B", "RACK A1-B1-L1", "s", 0.0);
        for _ in 0..MAX_LEDGER_ITEMS + 10 {
            reg.register_item(CargoCategory::Container, "A", "B", "SHIP-01", "s", 0.0);
        }
        assert_eq!(reg.items.len(), MAX_LEDGER_ITEMS);
        assert!(reg.find_by_code(&stored).is_some());
    }
}
