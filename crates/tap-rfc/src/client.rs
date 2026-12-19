#[allow(unused)]
use crate::error::{ParseError, ProtocolError};
use crate::event::Event;

#[derive(Debug, PartialEq, Clone)]
pub enum ServerMessage {
    Ok(Option<String>),
    Err { code: u16, name: String },
    Evt(Event),
}

pub fn parse_server_line(line: &str) -> Result<ServerMessage, ParseError> {
    if line.is_empty() {
        return Err(ParseError::EmptyLine);
    }
    unimplemented!()
}
