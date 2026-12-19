use super::error::ProtocolError;

// A server reply to one command: either OK (with optional data) or ERR
#[derive(Debug, PartialEq, Clone)]
pub enum Response {
    Ok(Option<String>), // Text after "OK", e.g. "connected" or a JSON string. None = bare "OK"
    Err(ProtocolError), // The error to send as "ERR <code> <NAME>"
}

impl Response {
    // Builds the line to send, without the \n (the server adds it)
    pub fn to_line(&self) -> String {
        match self {
            Response::Ok(None) => "OK".to_string(),
            Response::Ok(Some(data)) => format!("OK {data}"), // data is taken out of Some
            Response::Err(e) => format!("ERR {} {}", e.code(), e.name()),
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn response_test() {
        assert_eq!(Response::Ok(None).to_line(), "OK".to_string());
        assert_eq!(
            Response::to_line(&Response::Ok(Some("connected".to_string()))),
            "OK connected".to_string()
        );
        assert_eq!(
            Response::to_line(&Response::Err(ProtocolError::NameInUse)),
            "ERR 201 NAME_IN_USE"
        );
    }
}
