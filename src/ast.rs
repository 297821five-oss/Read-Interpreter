#[derive(Debug)]
pub enum Operand
{
    Literal(i32),
    String(String),
    Char(char),
    Identifier(String),
    Boolean(bool),
}

#[derive(Debug)]
#[allow(non_snake_case)]
pub enum MathOP
{
    Add,
    Sub,
    Mul,
    Div,
}

#[derive(Debug, Clone)]
pub enum Value
{
    Integer(i32),
    String(String),
    Char(char),
    Boolean(bool),
}

#[derive(Debug)]
pub struct IfBranch
{
    pub condition: Box<Instruction>,
    pub body: Vec<Instruction>,
}

#[derive(Debug)]
#[allow(non_snake_case)]
pub enum Instruction
{
    Add(Operand, Operand),
    Sub(Operand, Operand),
    Mul(Operand, Operand),
    Div(Operand, Operand),
    Mutate(MathOP, String, Operand),
    Declare(String, Operand),
    Print(Operand),
    PrintExpression(Box<Instruction>),
    Compare(Operand, Comparison, Operand),
    If
    {
        branch: Vec<IfBranch>,
        else_body: Vec<Instruction>,
    },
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
