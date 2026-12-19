/*
Comments will describe what the data in the variable represents
*/

use crate::error::ParseError;
use std::str::FromStr;

pub const MAX_LINE_LEN: usize = 1024;

#[derive(Debug, Clone, PartialEq)]
pub enum ChatScope {
    Global,
    Group,
    Room,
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
    Group(GroupAction), // GROUP <GroupAction>
    Move(String),       // direction of the Move: MOVE <direction>
    Connect(String),
    Take(String),            // item taken by player: TAKE <item>
    Drop(String),            // item dropped by player: DROP <item>
    Talk(String),            // Name of the npc: TALK <npc>
    Attack(String),          // ATTACK <npc>
    Quest(String),           // QUEST <npc>
    Chat(ChatScope, String), // CHAT <SCOPE> <MSG>
    UseItem(String),         // USE_ITEM <item>
    Defend,
    Flee,
    Look,
    Quit,
    Inventory,
    Status,
    Who,
    Quests,
}

fn parse_chat(args: &str) -> Result<Command, ParseError> {
    if args.is_empty() {
        return Err(ParseError::MissingArgument("CHAT".to_string()));
    }

    // Get the scope and the message
    let (scope, msg) = match args.split_once(' ') {
        Some((scope, msg)) => (scope, msg),
        None => (args, ""),
    };

    // Normalize it
    let scope_upper = scope.to_uppercase();

    match scope_upper.as_str() {
        // All of them need extra arg <MSG>
        "GLOBAL" | "GROUP" | "ROOM" => {
            if msg.is_empty() {
                return Err(ParseError::MissingArgument("CHAT".to_string()));
            }
            if scope_upper == "GLOBAL" {
                Ok(Command::Chat(ChatScope::Global, msg.to_string()))
            } else if scope_upper == "GROUP" {
                Ok(Command::Chat(ChatScope::Group, msg.to_string()))
            } else {
                Ok(Command::Chat(ChatScope::Room, msg.to_string()))
            }
        }
        // Unknown Scope
        _ => Err(ParseError::InvalidScope(scope.to_string())),
    }
}

// Command with no argument (LOOK, QUIT, ...): error if 'args' is not empty.
fn no_args(args: &str, name: &str, cmd: Command) -> Result<Command, ParseError> {
    if args.is_empty() {
        Ok(cmd)
    } else {
        Err(ParseError::UnexpectedArgument(name.to_string()))
    }
}

// Command with one argument (MOVE, TAKE, ...): 'build' is the variable of constructor.
fn one_arg(args: &str, name: &str, build: fn(String) -> Command) -> Result<Command, ParseError> {
    if args.is_empty() {
        Err(ParseError::MissingArgument(name.to_string()))
    } else {
        Ok(build(args.to_string()))
    }
}

// Parses what follows GROUP: "<ACTION> [<TARGET>]", for example "INVITE bob".
fn parse_group(args: &str) -> Result<GroupAction, ParseError> {
    // Check if it is empty
    if args.is_empty() {
        return Err(ParseError::MissingArgument("GROUP".to_string()));
    }

    // Split the action and target
    let (action, target) = match args.split_once(' ') {
        Some((action, target)) => (action, target),
        None => (args, ""),
    };

    // Normalize everything to uppercase
    let action_upper = action.to_uppercase();
    match action_upper.as_str() {
        // If these events have targets they're wrong for example
        // GROUP LEAVE/CREATE <bob> | bob here is not expected
        "CREATE" | "LEAVE" => {
            if !target.is_empty() {
                return Err(ParseError::UnexpectedArgument("GROUP".to_string()));
            }
            if action_upper == "CREATE" {
                Ok(GroupAction::Create)
            } else {
                Ok(GroupAction::Leave)
            }
        }

        // On other hand these two GroupActions expected extra arguments
        // For instance GROUP INVITE/JOIN <bob> | bob here is expected and mandatory
        "INVITE" => {
            if target.is_empty() {
                return Err(ParseError::MissingArgument("INVITE".to_string()));
            }
            Ok(GroupAction::Invite(target.to_string()))
        }
        "JOIN" => {
            if target.is_empty() {
                return Err(ParseError::MissingArgument("JOIN".to_string()));
            }
            Ok(GroupAction::Join(target.to_string()))
        }
        // If it does not match the available group actions return InvalidGroupAction error.
        _ => Err(ParseError::InvalidGroupAction(action.to_string())),
    }
}

// MOVE north\n (OK)
// LOOK\r\n (OK)
// LOOK\x07\n (ParseError::NonPrintableCharacter)
// \n (ParseError::EmptyLine)
// DANCE\n (ParseError::UnknownCommand)
impl FromStr for Command {
    type Err = ParseError;

    fn from_str(s: &str) -> Result<Self, ParseError> {
        let s_len: usize = s.len();
        if s_len > MAX_LINE_LEN {
            return Err(ParseError::LineTooLong(s_len));
        }

        // Trim to remove edge control characters (expected)
        let trimmed: &str = s.trim();

        // Check empty string
        if trimmed.is_empty() {
            return Err(ParseError::EmptyLine);
        }

        // Check if there are control characters in the string
        // L\nOOK for example
        let control_char: bool = trimmed.chars().any(char::is_control);
        if control_char {
            return Err(ParseError::NonPrintableCharacter);
        }

        let (command, args) = match trimmed.split_once(' ') {
            Some((command, args)) => (command, args),
            None => (trimmed, ""),
        };

        let command_upper: String = command.to_uppercase();
        // Converts a 'String' into a mutable string slice
        match command_upper.as_str() {
            "LOOK" => no_args(args, "LOOK", Command::Look),
            "QUIT" => no_args(args, "QUIT", Command::Quit),
            "INVENTORY" => no_args(args, "INVENTORY", Command::Inventory),
            "STATUS" => no_args(args, "STATUS", Command::Status),
            "WHO" => no_args(args, "WHO", Command::Who),
            "QUESTS" => no_args(args, "QUESTS", Command::Quests),
            "DEFEND" => no_args(args, "DEFEND", Command::Defend),
            "FLEE" => no_args(args, "FLEE", Command::Flee),
            "CONNECT" => one_arg(args, "CONNECT", Command::Connect),
            "MOVE" => one_arg(args, "MOVE", Command::Move),
            "TAKE" => one_arg(args, "TAKE", Command::Take),
            "DROP" => one_arg(args, "DROP", Command::Drop),
            "TALK" => one_arg(args, "TALK", Command::Talk),
            "ATTACK" => one_arg(args, "ATTACK", Command::Attack),
            "QUEST" => one_arg(args, "QUEST", Command::Quest),
            "USE_ITEM" => one_arg(args, "USE_ITEM", Command::UseItem),
            "CHAT" => parse_chat(args),
            "GROUP" => Ok(Command::Group(parse_group(args)?)),
            _ => Err(ParseError::UnknownCommand(command.to_string())),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_defend_flee_and_use_item() {
        assert_eq!("DEFEND".parse::<Command>(), Ok(Command::Defend));
        assert_eq!("FLEE".parse::<Command>(), Ok(Command::Flee));
        assert_eq!(
            "DEFEND now".parse::<Command>(),
            Err(ParseError::UnexpectedArgument("DEFEND".to_string()))
        );
        assert_eq!(
            "USE_ITEM".parse::<Command>(),
            Err(ParseError::MissingArgument("USE_ITEM".to_string()))
        );
        assert_eq!(
            "USE_ITEM Healing Potion".parse::<Command>(),
            Ok(Command::UseItem("Healing Potion".to_string()))
        );
    }

    #[test]
    fn parse_look() {
        // assert_eq!("LOOK".parse::<Command>(), Ok(Command::Look));
        assert_eq!("LOOK".parse::<Command>(), Ok(Command::Look));
        assert_eq!("look".parse::<Command>(), Ok(Command::Look));
        assert_eq!("look\n\r".parse::<Command>(), Ok(Command::Look));
        assert_eq!(
            "lo\nok\r".parse::<Command>(),
            Err(ParseError::NonPrintableCharacter)
        );
        assert_eq!("\r\n\n\n\r".parse::<Command>(), Err(ParseError::EmptyLine));
    }

    #[test]
    fn parse_move() {
        assert_eq!(
            "move".parse::<Command>(),
            Err(ParseError::MissingArgument("MOVE".to_string()))
        );
        assert_eq!(
            "MOVE".parse::<Command>(),
            Err(ParseError::MissingArgument("MOVE".to_string()))
        );
        assert_eq!(
            "MOVE NORTH".parse::<Command>(),
            Ok(Command::Move("NORTH".to_string()))
        );
        assert_eq!(
            "\n\nMOVE SOUTH\n\n\n\n\r".parse::<Command>(),
            Ok(Command::Move("SOUTH".to_string()))
        );
        assert_eq!(
            "M\nOVE SOUTH\n\n\n\n\r".parse::<Command>(),
            Err(ParseError::NonPrintableCharacter)
        );
        assert_eq!(
            "\rMOVE\n\n\n\r".parse::<Command>(),
            Err(ParseError::MissingArgument("MOVE".to_string()))
        );
    }

    // A word that is not a command at all: the error keeps the word the client typed.
    #[test]
    fn rejects_unknown_command() {
        // Plain unknown command.
        assert_eq!(
            "DANCE".parse::<Command>(),
            Err(ParseError::UnknownCommand("DANCE".to_string()))
        );
        // Only the first word is reported, in the case the client typed it.
        assert_eq!(
            "dance now".parse::<Command>(),
            Err(ParseError::UnknownCommand("dance".to_string()))
        );
    }

    // LOOK, QUIT, WHO... take no argument, so any extra text is an error.
    #[test]
    fn rejects_argument_on_no_arg_commands() {
        // The error names the command that received the extra argument.
        assert_eq!(
            "LOOK banana".parse::<Command>(),
            Err(ParseError::UnexpectedArgument("LOOK".to_string()))
        );
        assert_eq!(
            "QUIT now".parse::<Command>(),
            Err(ParseError::UnexpectedArgument("QUIT".to_string()))
        );
        assert_eq!(
            "WHO me".parse::<Command>(),
            Err(ParseError::UnexpectedArgument("WHO".to_string()))
        );
    }

    // The commands that take no argument parse fine when used alone.
    #[test]
    fn parses_commands_without_arguments() {
        assert_eq!("QUIT".parse::<Command>(), Ok(Command::Quit));
        assert_eq!("INVENTORY".parse::<Command>(), Ok(Command::Inventory));
        assert_eq!("STATUS".parse::<Command>(), Ok(Command::Status));
        assert_eq!("WHO".parse::<Command>(), Ok(Command::Who));
        assert_eq!("QUESTS".parse::<Command>(), Ok(Command::Quests));
    }

    // Only the command word is case-insensitive. The argument must stay exactly as typed.
    #[test]
    fn keeps_argument_case_and_spaces() {
        // Multi-word argument: the space and the capital letters are kept.
        assert_eq!(
            "TAKE Healing Potion".parse::<Command>(),
            Ok(Command::Take("Healing Potion".to_string()))
        );
        // Lower case command word, same argument.
        assert_eq!(
            "take Healing Potion".parse::<Command>(),
            Ok(Command::Take("Healing Potion".to_string()))
        );
        // A player name keeps its capital letter.
        assert_eq!(
            "CONNECT Alice".parse::<Command>(),
            Ok(Command::Connect("Alice".to_string()))
        );
    }

    // Commands that need an argument fail when it is missing.
    #[test]
    fn rejects_missing_argument() {
        // The error names the command that is missing its argument.
        assert_eq!(
            "TAKE".parse::<Command>(),
            Err(ParseError::MissingArgument("TAKE".to_string()))
        );
        assert_eq!(
            "CONNECT".parse::<Command>(),
            Err(ParseError::MissingArgument("CONNECT".to_string()))
        );
        assert_eq!(
            "ATTACK".parse::<Command>(),
            Err(ParseError::MissingArgument("ATTACK".to_string()))
        );
    }

    // GROUP <ACTION> [<TARGET>]: the four valid actions.
    #[test]
    fn parses_group() {
        // CREATE and LEAVE take no target.
        assert_eq!(
            "GROUP CREATE".parse::<Command>(),
            Ok(Command::Group(GroupAction::Create))
        );
        // The action is case-insensitive.
        assert_eq!(
            "group leave".parse::<Command>(),
            Ok(Command::Group(GroupAction::Leave))
        );
        // INVITE takes a player name.
        assert_eq!(
            "GROUP INVITE bob".parse::<Command>(),
            Ok(Command::Group(GroupAction::Invite("bob".to_string())))
        );
        // JOIN takes a group id.
        assert_eq!(
            "GROUP JOIN g1".parse::<Command>(),
            Ok(Command::Group(GroupAction::Join("g1".to_string())))
        );
    }

    // GROUP with a missing action, a missing target, an unknown action or an extra target.
    #[test]
    fn rejects_bad_group() {
        // No action at all.
        assert_eq!(
            "GROUP".parse::<Command>(),
            Err(ParseError::MissingArgument("GROUP".to_string()))
        );
        // INVITE and JOIN need a target.
        assert_eq!(
            "GROUP INVITE".parse::<Command>(),
            Err(ParseError::MissingArgument("INVITE".to_string()))
        );
        assert_eq!(
            "GROUP JOIN".parse::<Command>(),
            Err(ParseError::MissingArgument("JOIN".to_string()))
        );
        // Action that does not exist: the error keeps the word typed.
        assert_eq!(
            "GROUP DANCE".parse::<Command>(),
            Err(ParseError::InvalidGroupAction("DANCE".to_string()))
        );
        // CREATE must not receive a target.
        assert_eq!(
            "GROUP CREATE bob".parse::<Command>(),
            Err(ParseError::UnexpectedArgument("GROUP".to_string()))
        );
    }

    // The limit is 1024 bytes per line: exactly 1024 passes, 1025 fails.
    #[test]
    fn enforces_line_length_limit() {
        // "MOVE " is 5 bytes, so 1019 more bytes makes exactly 1024.
        let at_limit = format!("MOVE {}", "A".repeat(MAX_LINE_LEN - 5));
        assert!(at_limit.parse::<Command>().is_ok());

        // One byte more than the limit: the error carries the real size.
        let over_limit = format!("MOVE {}", "A".repeat(MAX_LINE_LEN - 4));
        assert_eq!(
            over_limit.parse::<Command>(),
            Err(ParseError::LineTooLong(MAX_LINE_LEN + 1))
        );
    }

    #[test]
    fn parse_chat() {
        // It keeps inner spaces
        assert_eq!(
            "CHAT GLOBAL HELLO   WORLD".parse::<Command>(),
            Ok(Command::Chat(
                ChatScope::Global,
                "HELLO   WORLD".to_string()
            ))
        );
        // Accepts everything lower case
        assert_eq!(
            "chat room hi".parse::<Command>(),
            Ok(Command::Chat(ChatScope::Room, "hi".to_string()))
        );
        assert_eq!(
            "CHAT GROUP go north".parse::<Command>(),
            Ok(Command::Chat(ChatScope::Group, "go north".to_string()))
        );
        assert_eq!(
            "CHAT\n‍💼🧑‍💼\n\n\n".parse::<Command>(),
            Err(ParseError::NonPrintableCharacter)
        );
    }

    // CHAT <SCOPE> <MSG> with a missing scope, a missing message or an unknown scope.
    #[test]
    fn rejects_bad_chat() {
        // No scope and no message.
        assert_eq!(
            "CHAT".parse::<Command>(),
            Err(ParseError::MissingArgument("CHAT".to_string()))
        );
        // Valid scope, but nothing to say.
        assert_eq!(
            "CHAT GLOBAL".parse::<Command>(),
            Err(ParseError::MissingArgument("CHAT".to_string()))
        );
        // Scope that does not exist: the error keeps the word typed.
        assert_eq!(
            "CHAT EVERYONE hi".parse::<Command>(),
            Err(ParseError::InvalidScope("EVERYONE".to_string()))
        );
    }
}
