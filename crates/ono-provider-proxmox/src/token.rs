//! PVE API token file grammar (ADR-0007, SPEC F04).

/// Why a token file was refused. Never carries any part of the file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenError {
    NotUtf8,
    TooLong,
    BadCharacter,
    BadShape,
}

impl std::fmt::Display for TokenError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::NotUtf8 => "token file is not UTF-8",
            Self::TooLong => "token file is longer than 512 bytes",
            Self::BadCharacter => {
                "token file contains whitespace, a control character or an unexpected separator"
            }
            Self::BadShape => "token file is not of the form USER@REALM!TOKENID=SECRET",
        })
    }
}

/// A parsed token. `Debug` never prints the secret; the value is only reachable through
/// [`Token::authorization_value`], which the transport writes into a request in memory.
pub struct Token {
    header: String,
    token_id: String,
}

impl std::fmt::Debug for Token {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Token({}=<redacted>)", self.token_id)
    }
}

impl Token {
    /// Parses the file: one line, optional trailing newline, at most 512 bytes, strict
    /// character set so that no header or request can be injected.
    ///
    /// # Errors
    /// [`TokenError`] naming the rule that failed, never the content.
    pub fn parse(bytes: &[u8]) -> Result<Self, TokenError> {
        if bytes.len() > 513 {
            return Err(TokenError::TooLong);
        }
        let text = std::str::from_utf8(bytes).map_err(|_| TokenError::NotUtf8)?;
        let text = text.strip_suffix('\n').unwrap_or(text);
        if text.len() > 512 {
            return Err(TokenError::TooLong);
        }
        let allowed = |c: char| c.is_ascii_alphanumeric() || "@!=-_.".contains(c);
        if !text.chars().all(allowed) {
            return Err(TokenError::BadCharacter);
        }
        let (id, secret) = text.split_once('=').ok_or(TokenError::BadShape)?;
        let (user, token_name) = id.split_once('!').ok_or(TokenError::BadShape)?;
        let (user_name, realm) = user.split_once('@').ok_or(TokenError::BadShape)?;
        if user_name.is_empty()
            || realm.is_empty()
            || token_name.is_empty()
            || secret.is_empty()
            || secret.contains('=')
            || token_name.contains('!')
            || realm.contains('@')
        {
            return Err(TokenError::BadShape);
        }
        Ok(Self {
            header: format!("PVEAPIToken={text}"),
            token_id: id.to_owned(),
        })
    }

    /// The value of the `Authorization` header.
    #[must_use]
    pub fn authorization_value(&self) -> &str {
        &self.header
    }

    /// `USER@REALM!TOKENID`, safe to show.
    #[must_use]
    pub fn token_id(&self) -> &str {
        &self.token_id
    }
}
