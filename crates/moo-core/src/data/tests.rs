use super::*;

mod ip_tests {
    const PROTECTED_IP_TERMS: &[&str] = &[
        "psilon",
        "bulrathi",
        "sakkra",
        "klackon",
        "darlok",
        "mrrshan",
        "alkari",
        "meklar",
        "silicoid",
        "trilarian",
        "gnolam",
        "elerian",
        "antaran",
    ];

    #[test]
    fn embedded_data_files_contain_no_protected_ip_terms() {
        let files: &[(&str, &str)] = &[
            ("techs.ron", include_str!("../../../../assets/data/techs.ron")),
            (
                "buildings.ron",
                include_str!("../../../../assets/data/buildings.ron"),
            ),
            ("hulls.ron", include_str!("../../../../assets/data/hulls.ron")),
            (
                "weapons.ron",
                include_str!("../../../../assets/data/weapons.ron"),
            ),
            (
                "systems.ron",
                include_str!("../../../../assets/data/systems.ron"),
            ),
            (
                "events.ron",
                include_str!("../../../../assets/data/events.ron"),
            ),
            (
                "traits.ron",
                include_str!("../../../../assets/data/traits.ron"),
            ),
            ("races.ron", include_str!("../../../../assets/data/races.ron")),
            (
                "leaders.ron",
                include_str!("../../../../assets/data/leaders.ron"),
            ),
            (
                "goods.json",
                include_str!("../../../../assets/data/goods.json"),
            ),
            (
                "megastructures.json",
                include_str!("../../../../assets/data/megastructures.json"),
            ),
        ];

        for (file_name, content) in files {
            let lower = content.to_lowercase();
            for term in PROTECTED_IP_TERMS {
                assert!(
                    !lower.contains(term),
                    "Geschützter Begriff '{term}' gefunden in assets/data/{file_name}"
                );
            }
        }
    }

    #[test]
    fn all_hulls_have_valid_blueprint_slot_grids() {
        let db = super::GameDatabase::load_embedded().expect("embedded db");
        assert!(!db.hulls.is_empty());
        for hull in &db.hulls {
            let slots = hull.blueprint_slots();
            assert!(
                slots.len() >= 6,
                "Hull '{}' must provide at least 6 blueprint slots",
                hull.id.as_str()
            );
            assert!(
                slots.iter().any(|s| s.kind == super::HullSlotKind::Weapon),
                "Hull '{}' must have at least 1 weapon slot",
                hull.id.as_str()
            );
            assert!(
                slots.iter().any(|s| s.kind == super::HullSlotKind::Drive),
                "Hull '{}' must have at least 1 drive slot",
                hull.id.as_str()
            );
            for slot in &slots {
                assert!(
                    (0.05..=0.95).contains(&slot.x) && (0.05..=0.95).contains(&slot.y),
                    "Hull '{}' slot coords out of bounds: ({}, {})",
                    hull.id.as_str(),
                    slot.x,
                    slot.y
                );
            }
        }
    }
}
