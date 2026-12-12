/*
Comments will describe what the data in the variable represents
*/
use std::str::FromStr;
use crate::error::ParseError;

#[derive(Debug, Clone, PartialEq)]
pub enum ChatScope {
    Global,
    Room,
    Group,
}

#[derive(Debug, Clone, PartialEq)]
pub enum GroupAction {
    Invite(String), // name of the user: GROUP INVITE <user>
    Join(String),   // Here it will represent the ID of the group: GROUP JOIN <group>
    Create,
    Leave,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    Group(GroupAction),
    Move(String), // direction of the Move: MOVE <direction>
    Connect(String),
    Take(String),   // item taken by player: TAKE <item>
    Drop(String),   // item dropped by player: DROP <item>
    Talk(String),   // Name of the npc: TALK <npc>
    Attack(String), // ATTACK <npc>
    Quest(String),  // QUEST <npc>
    Chat(ChatScope, String),
    Look,
    Quit,
    Inventory,
    Status,
    Who,
    Quests,
}

impl FromStr for Command {
    type Err = ParseError;
    fn from_str(s: &str) -> Result<Self, ParseError> {
        unimplemented!();
    }
}