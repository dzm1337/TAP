use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// JSON representation returned by 'LOOK'.
/// Example: '{"room": {...}, "players": ["Alice"], "items": ["Potion"], "npcs": ["Guide"]}'
#[derive(Serialize, Deserialize, Debug, PartialEq, Clone)]
pub struct RoomView {
    /// Details about the current room. Example: "room":  {"id": "here.loc", ...}
    pub room: Room,
    /// Names of the players currently in the room. Example: "players": ["Alice", "Bob"]
    pub players: Vec<String>,
    /// Names of the items currently in the room. Example: "items": ["Healing Potion"]
    pub items: Vec<String>,
    /// Names of the non-player characters currently in the room. Example: "npcs": ["Guide"]
    pub npcs: Vec<String>,
}

/// Description of a room and its exits.
/// Example: {"id": "here.loc", "name": "Town Square", "description": "A busy square.", "exits": {"here.loc": "exit"}}
#[derive(Serialize, Deserialize, Debug, PartialEq, Clone)]
pub struct Room {
    /// Unique identifier of the room. Example: "id": "here.loc"
    pub id: String,
    /// Display name of the room. Example: "name": "Town Square"
    pub name: String,
    /// Text description of the room. Example: "description": "A busy square."
    pub description: String,
    /// Maps exit names or directions to destination room IDs.
    /// Example: "exits": {"here.loc": "exit"}
    pub exits: HashMap<String, String>,
}

/// JSON representation of the result of an 'ATTACK' command.
/// Example: {"attacker_hp": 90, "target_hp": 0, "enemy_damage": 5, "damage": 20, "status": "defeated"}
#[derive(Serialize, Deserialize, Debug, PartialEq, Clone)]
pub struct Attack {
    /// The attacker's remaining hit points. Example: "attacker_hp": 90
    pub attacker_hp: u32,
    /// The target's remaining hit points. Example: "target_hp": 0
    pub target_hp: u32,
    /// Damage done by the enemy's counterattack, when applicable.
    /// Example: "enemy_damage": 5 or "enemy_damage": null
    pub enemy_damage: Option<u32>,
    /// Damage dealt by the attacker's attack. Example: "damage": 20
    pub damage: u32,
    /// Textual status or outcome of the attack. Example: "status": "defeated"
    pub status: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_rfc_look_example() {
        let json = r#"{ "room": { "id": "loc.bakery", "name": "Village Bakery", "description": "A warm bakery filled with the scent of fresh bread.", "exits": {"south": "loc.square"} }, "players": ["alice"], "items": ["item.herbs"], "npcs": ["npc.baker"] }"#;
        let view: RoomView = serde_json::from_str(json).unwrap();
        assert_eq!(view.room.id, "loc.bakery");
        assert_eq!(view.room.exits["south"], "loc.square");
    }
}
