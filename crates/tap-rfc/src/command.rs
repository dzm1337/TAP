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
    Look,
    Quit,
    Inventory,
    Status,
    Who,
    Quests,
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

fn _parse_chat(_args: &str) -> Result<Command, ParseError> {
    // TODO: add 'parse_chat(args)' for CHAT <SCOPE> <MSG> (scope Global/Room/Group, message kept as typed)
    // and its "CHAT" arm in 'from_str', then add tests for it.
    todo!();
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
            "CONNECT" => one_arg(args, "CONNECT", Command::Connect),
            "MOVE" => one_arg(args, "MOVE", Command::Move),
            "TAKE" => one_arg(args, "TAKE", Command::Take),
            "DROP" => one_arg(args, "DROP", Command::Drop),
            "TALK" => one_arg(args, "TALK", Command::Talk),
            "ATTACK" => one_arg(args, "ATTACK", Command::Attack),
            "QUEST" => one_arg(args, "QUEST", Command::Quest),
            "GROUP" => Ok(Command::Group(parse_group(args)?)),
            _ => Err(ParseError::UnknownCommand(command.to_string())),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
            "MOVE SOUTH\n\n\n\n\r".parse::<Command>(),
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

    #[test]
    fn rejects_unknown_command() {
        assert_eq!(
            "DANCE".parse::<Command>(),
            Err(ParseError::UnknownCommand("DANCE".to_string()))
        );
        assert_eq!(
            "dance now".parse::<Command>(),
            Err(ParseError::UnknownCommand("dance".to_string()))
        );
    }

    #[test]
    fn rejects_argument_on_no_arg_commands() {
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

    #[test]
    fn parses_commands_without_arguments() {
        assert_eq!("QUIT".parse::<Command>(), Ok(Command::Quit));
        assert_eq!("INVENTORY".parse::<Command>(), Ok(Command::Inventory));
        assert_eq!("STATUS".parse::<Command>(), Ok(Command::Status));
        assert_eq!("WHO".parse::<Command>(), Ok(Command::Who));
        assert_eq!("QUESTS".parse::<Command>(), Ok(Command::Quests));
    }

    #[test]
    fn keeps_argument_case_and_spaces() {
        // The parser must not change what the player wrote.
        assert_eq!(
            "TAKE Healing Potion".parse::<Command>(),
            Ok(Command::Take("Healing Potion".to_string()))
        );
        assert_eq!(
            "take Healing Potion".parse::<Command>(),
            Ok(Command::Take("Healing Potion".to_string()))
        );
        assert_eq!(
            "CONNECT Alice".parse::<Command>(),
            Ok(Command::Connect("Alice".to_string()))
        );
    }

    #[test]
    fn rejects_missing_argument() {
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

    #[test]
    fn parses_group() {
        assert_eq!(
            "GROUP CREATE".parse::<Command>(),
            Ok(Command::Group(GroupAction::Create))
        );
        assert_eq!(
            "group leave".parse::<Command>(),
            Ok(Command::Group(GroupAction::Leave))
        );
        assert_eq!(
            "GROUP INVITE bob".parse::<Command>(),
            Ok(Command::Group(GroupAction::Invite("bob".to_string())))
        );
        assert_eq!(
            "GROUP JOIN g1".parse::<Command>(),
            Ok(Command::Group(GroupAction::Join("g1".to_string())))
        );
    }

    #[test]
    fn rejects_bad_group() {
        assert_eq!(
            "GROUP".parse::<Command>(),
            Err(ParseError::MissingArgument("GROUP".to_string()))
        );
        assert_eq!(
            "GROUP INVITE".parse::<Command>(),
            Err(ParseError::MissingArgument("INVITE".to_string()))
        );
        assert_eq!(
            "GROUP JOIN".parse::<Command>(),
            Err(ParseError::MissingArgument("JOIN".to_string()))
        );
        assert_eq!(
            "GROUP DANCE".parse::<Command>(),
            Err(ParseError::InvalidGroupAction("DANCE".to_string()))
        );
        assert_eq!(
            "GROUP CREATE bob".parse::<Command>(),
            Err(ParseError::UnexpectedArgument("GROUP".to_string()))
        );
    }

    #[test]
    fn enforces_line_length_limit() {
        // "MOVE " is 5 bytes, so 1019 more bytes makes exactly 1024.
        let at_limit = format!("MOVE {}", "A".repeat(MAX_LINE_LEN - 5));
        assert!(at_limit.parse::<Command>().is_ok());

        let over_limit = format!("MOVE {}", "A".repeat(MAX_LINE_LEN - 4));
        assert_eq!(
            over_limit.parse::<Command>(),
            Err(ParseError::LineTooLong(MAX_LINE_LEN + 1))
        );
    }
}
