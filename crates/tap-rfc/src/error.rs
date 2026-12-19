/*
Comments will describe what the data in the variable represents
*/
use thiserror::Error;

#[derive(Error, Debug, PartialEq, Clone)]
pub enum ParseError {
    // {0} is a placeholder for the value ingested by the variable
    #[error("unknown command: {0}")]
    UnknownCommand(String), // Name of the unknown command
    #[error("missing argument for {0}")]
    MissingArgument(String), // The command itself
    #[error("{0} does not accept arguments")]
    UnexpectedArgument(String), // The command itself (that does not accept args)
    #[error("invalid chat scope: {0}")]
    InvalidScope(String), // The invalid scope e.g: EVERYONE
    #[error("invalid group action: {0}")]
    InvalidGroupAction(String), // The invalid subcommand e.g: DANCE
    #[error("line too long: {0} bytes")]
    LineTooLong(usize), // The size of the line
    #[error("empty line")]
    EmptyLine,
    #[error("line contains a non-printable character")]
    NonPrintableCharacter, // 0->31 / 127 ascii and utf8 invalid chars use char::is_control
}

// It does not derive from Error because does not send any messages only codes
#[derive(Debug, PartialEq, Clone)]
pub enum ProtocolError {
    NameInUse,          // 201
    NoExit,             // 301
    NotInGroup,         // 401
    AlreadyInGroup,     // 402
    ItemNotFound,       // 404
    ItemNotInInventory, // 404
    NpcNotFound,        // 404
    NpcNotHostile,      // 405
    NoQuestAvailable,   // 406
    ConnectionFailed,   // 900
    SendFailed,         // 901
    BadRequest,         // not in the RFC (malformed line) i'll choose 400 like the default one
    DefendLimit,        // > 2 per 5 sliding window 407
    NotInCombat,        // Try to use flee / defend but not in combat 408
    InCombat,           // 409 can not MOVE/FLEE while in battle
}

impl ProtocolError {
    pub fn code(&self) -> u16 {
        match self {
            ProtocolError::NameInUse => 201,
            ProtocolError::NoExit => 301,
            ProtocolError::NotInGroup => 401,
            ProtocolError::AlreadyInGroup => 402,
            ProtocolError::ItemNotFound
            | ProtocolError::ItemNotInInventory
            | ProtocolError::NpcNotFound => 404,
            ProtocolError::NpcNotHostile => 405,
            ProtocolError::NoQuestAvailable => 406,
            ProtocolError::ConnectionFailed => 900,
            ProtocolError::SendFailed => 901,
            ProtocolError::BadRequest => 400,
            ProtocolError::DefendLimit => 407,
            ProtocolError::NotInCombat => 408,
            ProtocolError::InCombat => 409,
        }
    }
    pub fn name(&self) -> &'static str {
        match self {
            ProtocolError::NameInUse => "NAME_IN_USE",
            ProtocolError::NoExit => "NO_EXIT",
            ProtocolError::NotInGroup => "NOT_IN_GROUP",
            ProtocolError::AlreadyInGroup => "ALREADY_IN_GROUP",
            ProtocolError::ItemNotFound => "ITEM_NOT_FOUND",
            ProtocolError::ItemNotInInventory => "ITEM_NOT_IN_INVENTORY",
            ProtocolError::NpcNotFound => "NPC_NOT_FOUND",
            ProtocolError::NpcNotHostile => "NPC_NOT_HOSTILE",
            ProtocolError::NoQuestAvailable => "NO_QUEST_AVAILABLE",
            ProtocolError::ConnectionFailed => "CONNECTION_FAILED",
            ProtocolError::SendFailed => "SEND_FAILED",
            ProtocolError::BadRequest => "BAD_REQUEST",
            ProtocolError::DefendLimit => "DEFEND_LIMIT",
            ProtocolError::NotInCombat => "NOT_IN_COMBAT",
            ProtocolError::InCombat => "IN_COMBAT",
        }
    }
}

// Do not leak the ParseError text to the client
// The server uses it with ?
impl From<ParseError> for ProtocolError {
    fn from(_error: ParseError) -> Self {
        ProtocolError::BadRequest
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_exit() {
        assert_eq!(ProtocolError::NoExit.code(), 301);
        assert_eq!(ProtocolError::NoExit.name(), "NO_EXIT");
    }

    #[test]
    fn name_in_use() {
        assert_eq!(ProtocolError::NameInUse.code(), 201);
        assert_eq!(ProtocolError::NameInUse.name(), "NAME_IN_USE");
    }

    #[test]
    fn parse_error_becomes_bad_request() {
        let protocol_error: ProtocolError = ParseError::UnknownCommand("DANCE".to_string()).into();

        assert_eq!(protocol_error, ProtocolError::BadRequest);
        assert_eq!(protocol_error.code(), 400);
        assert_eq!(protocol_error.name(), "BAD_REQUEST");
    }
}
