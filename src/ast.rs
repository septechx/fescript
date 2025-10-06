use crate::lexer::Token;

#[derive(Debug, Clone)]
pub enum Stmt {
    Block(BlockStmt),
    Procedure(ProcedureStmt),
}

#[derive(Debug, Clone)]
pub struct BlockStmt {
    pub body: Vec<Stmt>,
}

#[derive(Debug, Clone)]
pub struct ProcedureStmt {
    pub name: String,
    pub body: Vec<Token>,
}
