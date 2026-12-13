//! The folder a disc goes into: ports whose programs are in one folder each
//! have their own.

use super::{game_copy, own_folder_name};
use std::path::Path;

#[test]
fn a_port_unpacks_into_a_folder_named_after_its_program() {
    let beside = Path::new("beside");
    let own = own_folder_name();
    assert_eq!(own, format!("{}-game", crate::host::launcher::program_name()));
    // Nothing there yet, or only another port's `game`: this port's own folder, to be filled.
    assert_eq!(game_copy(beside, |_| false), (beside.join(own), false));
}

#[test]
fn a_copy_stays_in_use_where_it_is() {
    let beside = Path::new("beside");
    // An earlier build's `game`, or one filled by hand, with its saves.
    assert_eq!(game_copy(beside, |folder| folder == beside.join("game")), (beside.join("game"), true));
    // The port's own folder comes first when both hold the game.
    assert_eq!(game_copy(beside, |_| true), (beside.join(own_folder_name()), true));
}
