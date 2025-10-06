use crate::{
    ast::{BlockStmt, ProcedureStmt, Stmt},
    lexer::Token,
};
use anyhow::{anyhow, bail, Result};

pub struct Parser {
    tokens: Vec<Token>,
    block: BlockStmt,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self {
            tokens,
            block: BlockStmt { body: vec![] },
        }
    }

    pub fn parse(&mut self) -> Result<BlockStmt> {
        while !self.tokens.is_empty() {
            let proc = Stmt::Procedure(self.parse_procedure()?);
            self.block.body.push(proc);
        }

        Ok(self.block.clone())
    }

    fn parse_procedure(&mut self) -> Result<ProcedureStmt> {
        self.expect(Token::Procedure)?;
        self.consume();

        let name = self.consume();
        let name = if let Token::Ident(name) = name {
            name
        } else {
            bail!("Expected identifier");
        };

        self.expect(Token::OpenCurly)?;
        self.consume();

        let mut procedure = ProcedureStmt { name, body: vec![] };

        while self.tokens[0] != Token::CloseCurly {
            procedure.body.push(self.consume());
        }

        self.consume();

        Ok(procedure)
    }

    fn expect(&mut self, token: Token) -> Result<()> {
        if (self.tokens.is_empty() || self.tokens[0] != token) {
            Err(anyhow!("Expected {:?}, found {:?}", token, self.tokens[0]))
        } else {
            Ok(())
        }
    }

    fn consume(&mut self) -> Token {
        self.tokens.remove(0)
    }
}
