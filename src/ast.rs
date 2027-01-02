#[derive(Debug, Clone)]
pub enum Operand
{
    Literal(i32),
    FLiteral(f32),
    String(String),
    Char(char),
    Identifier(String),
    Boolean(bool),
}

#[derive(Debug, Clone)]
pub struct WhileBlock
{
    pub body: Vec<Instruction>,
}

#[derive(Debug, Clone)]
#[allow(non_snake_case)]
pub enum MathOP
{
    Add,
    Sub,
    Mul,
    Div,
    Mod,
}

#[derive(Debug, Clone)]
pub enum Value
{
    Integer(i32),
    Float(f32),
    String(String),
    Char(char),
    Boolean(bool),
}

#[derive(Debug, Clone)]
pub struct IfBranch
{
    pub condition: Box<Instruction>,
    pub body: Vec<Instruction>,
}

pub struct Function
{
    pub parameters: Vec<String>,
    pub body: Vec<Instruction>,
}

#[derive(Debug, Clone)]
#[allow(non_snake_case)]
pub enum Instruction
{
    Add(Operand, Operand),
    Sub(Operand, Operand),
    Mul(Operand, Operand),
    Div(Operand, Operand),
    Mod(Operand, Operand),
    Mutate(MathOP, String, Operand),
    Declare(String, Operand),
    Print(Operand),
    PrintExpression(Box<Instruction>),
    Compare(Operand, Comparison, Operand),
    UpdBlkID(usize), 
    If
    {
        branch: Vec<IfBranch>,
        else_body: Vec<Instruction>,
    },

    While
    {
        condition: Box<Instruction>,
        body: Vec<Instruction>,
        blocks: Option<Vec<WhileBlock>>,
        start_block: Option<usize>,
    },

    For
    {
        init: Box<Instruction>,
        condition: Box<Instruction>,
        step: Box<Instruction>,
        body: Vec<Instruction>,
    },
    DefFunc
    {
        name: String,
        parameters: Vec<String>,
        body: Vec<Instruction>
    },
    Call(String, Vec<Operand>),
}

#[derive(Debug, Clone)]
pub enum Comparison
{
    Equal,
    NotEqual,
    Greater,
    Less,
    GreaterEqual,
    LessEqual,
}
