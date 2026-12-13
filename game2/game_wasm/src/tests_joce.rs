use super::*;

#[test]
fn pasangan_a_b_ditolak_dan_basis_tidak_valid() {
    let mut game = GameEngine::new(
        BRIDGE_LANDING_X,
        BRIDGE_Y,
        None,
    );
    game.load_inventory(&[0, 1]);

    // Pastikan pemain dekat jembatan dan sudah memiliki A serta B.
    assert!(game.near_bridge());
    assert_eq!(game.inventory_mask(), 0b0011);

    // A dan B bergantung linear, sehingga bukan basis R².
    assert!(!game.basis_is_valid(0, 1));
    assert!(!game.try_open_bridge(0, 1, 1.0, 1.0));
    assert!(!game.bridge_open());
}