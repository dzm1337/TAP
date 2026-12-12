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
