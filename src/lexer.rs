use once_cell::sync::Lazy;
use regex::Regex;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Token {
    Comma,
    Colon,
    Semicolon,

    OpenParen,
    CloseParen,
    OpenBracket,
    CloseBracket,
    OpenCurly,
    CloseCurly,

    // Literals
    Ident(String),
    String(String),
    Number(i32),

    // Keywords
    Procedure,
}

pub struct Lexer {
    input: String,
    position: usize,
    tokens: Vec<Token>,
}

impl Lexer {
    pub fn new(input: String) -> Self {
        Self {
            input,
            position: 0,
            tokens: vec![],
        }
    }

    fn next_token(&mut self) -> NextToken {
        if self.position >= self.input.len() {
            return NextToken::Eof;
        }

        let mut token = NextToken::None;
        for (regex, handler) in REGEXES.iter() {
            if let Some(m) = regex.find(&self.input[self.position..]) {
                if m.start() != 0 {
                    continue;
                }

                token = match handler(&self.input[self.position..self.position + m.end()]) {
                    Some(tk) => NextToken::Token(tk),
                    None => NextToken::None,
                };

                self.position += m.end();
                break;
            }
        }

        token
    }

    pub fn tokenize(&mut self) -> &[Token] {
        loop {
            match self.next_token() {
                NextToken::Token(tk) => self.tokens.push(tk),
                NextToken::Eof => break,
                NextToken::None => {}
            }
        }

        self.tokens.as_slice()
    }
}

enum NextToken {
    Token(Token),
    Eof,
    None,
}

type RegexHandler = Box<dyn Fn(&str) -> Option<Token> + Send + Sync + 'static>;

static REGEXES: Lazy<Vec<(Regex, RegexHandler)>> = Lazy::new(|| {
    vec![
        (Regex::new(r#"\s+"#).unwrap(), skip_handler()),
        (Regex::new(r#"^#[^\n]*"#).unwrap(), skip_handler()),
        (Regex::new(r#","#).unwrap(), token_handler(Token::Comma)),
        (Regex::new(r#":"#).unwrap(), token_handler(Token::Colon)),
        (Regex::new(r#";"#).unwrap(), token_handler(Token::Semicolon)),
        (
            Regex::new(r#"\("#).unwrap(),
            token_handler(Token::OpenParen),
        ),
        (
            Regex::new(r#"\)"#).unwrap(),
            token_handler(Token::CloseParen),
        ),
        (
            Regex::new(r#"\["#).unwrap(),
            token_handler(Token::OpenBracket),
        ),
        (
            Regex::new(r#"\]"#).unwrap(),
            token_handler(Token::CloseBracket),
        ),
        (
            Regex::new(r#"\{"#).unwrap(),
            token_handler(Token::OpenCurly),
        ),
        (
            Regex::new(r#"\}"#).unwrap(),
            token_handler(Token::CloseCurly),
        ),
        (
            Regex::new(r#"procedure"#).unwrap(),
            token_handler(Token::Procedure),
        ),
        (Regex::new(r#""([^"]*)""#).unwrap(), string_handler()),
        (Regex::new(r#"\d+"#).unwrap(), number_handler()),
        (
            Regex::new(r#"[a-zA-Z_][a-zA-Z0-9_]*"#).unwrap(),
            ident_handler(),
        ),
    ]
});

fn string_handler() -> RegexHandler {
    Box::new(|s| {
        let s = s
            .strip_prefix('"')
            .and_then(|s| s.strip_suffix('"'))
            .unwrap_or(s)
            .to_string();
        Some(Token::String(s))
    })
}

fn number_handler() -> RegexHandler {
    Box::new(|s| {
        let num = s.parse::<i32>().unwrap();

        Some(Token::Number(num))
    })
}

fn ident_handler() -> RegexHandler {
    Box::new(|s| {
        let s = s.to_string();
        Some(Token::Ident(s))
    })
}

fn token_handler(tk: Token) -> RegexHandler {
    Box::new(move |_| Some(tk.clone()))
}

fn skip_handler() -> RegexHandler {
    Box::new(|_| None)
}
