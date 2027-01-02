use crate::lexer::Token;
use crate::ast::{Instruction, Operand, Comparison, IfBranch, MathOP, WhileBlock};

pub struct Parser
{
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser
{
    fn peek(&mut self) -> Option<&Token>
    {
        self.tokens.get(self.pos)
    }

    fn next_token(&mut self) -> Option<&Token>
    {
        let tok = self.tokens.get(self.pos);
        if tok.is_some()
        {
            self.pos += 1;
        }
        tok
    }

    fn expect_token(&mut self, expected: Token) -> Result<(), String>
    {
        match self.next_token()
        {
            Some(token) if *token == expected => Ok(()),
            
            _ => Err(format!("Expected {:?}", expected))
        }
    }

    fn parse_operand(&mut self) -> Result<Operand, String>
    {
        match self.next_token()
        {
            Some(Token::Number(n)) => Ok(Operand::Literal(*n)),
            Some(Token::FNumber(n)) => Ok(Operand::FLiteral(*n)),
            Some(Token::Identifier(name)) => Ok(Operand::Identifier(name.clone())),
            Some(Token::String(text)) => Ok(Operand::String(text.clone())),
            Some(Token::Char(character)) => Ok(Operand::Char(*character)),
            Some(Token::Boolean(value)) => Ok(Operand::Boolean(*value)),
            other => Err(format!("Expected number or identifier, found {:?}", other)),
        }
    }

    fn expect(&mut self, expected: Token) -> Result<(), String>
    {
        match self.next_token()
        {
            Some(tok) if tok == &expected => Ok(()),
            other => Err(format!("Expected {:?}, found {:?}", expected, other)),
        }
    }

    fn parse_binary_op(&mut self, prep: Token) -> Result<(Operand, Operand), String>
    {
        let left = self.parse_operand()?;
        self.expect(prep)?;
        let right = self.parse_operand()?;
        Ok((left, right))
    }

    fn parse_ref(&mut self) -> Result<String, String>
    {
        match self.next_token()
        {
            Some(Token::Ampersand) =>
            {
                match self.next_token()
                {
                    Some(Token::Identifier(name)) => Ok(name.clone()),

                    _ => Err("Expected Identifier after '&'".into()),
                }
            },

            _ => Err("Expected Reference (&identifier)".into()),
        }
    }

    fn parse_for(&mut self) -> Result<Instruction, String>
    {
        let init = Box::new(self.parse_instruction()?);
        self.expect_token(Token::Arrow)?;

        //I dedicate this condition variable name to Chuncle Steve on Discord(The old name was poop)
        let condition = Box::new(self.parse_condition()?);
        self.expect_token(Token::Arrow)?;

        let step = Box::new(self.parse_instruction()?);

        self.expect_token(Token::OpenBrack)?;

        let body = self.parse_block()?;
        self.expect_token(Token::EndFor)?;

        Ok(Instruction::For
            {
                init,
                condition,
                step,
                body,
            })
    }

    fn parse_while(&mut self) -> Result<Instruction, String>
    {
        let condition = self.parse_condition()?; 

        let start_block = if self.peek() == Some(&Token::Colon)
        {
            self.next_token();
            self.expect_token(Token::Arrow)?;

            match self.next_token()
            {
                Some(Token::Number(n)) => Some(*n as usize),
                _ => return Err("Expected Block ID After '->'".into()),
            }
        }
        else
        {
            None
        };

        self.expect_token(Token::OpenBrack)?;

        let (body, block) = if start_block.is_some()
        {
            (Vec::new(), Some(self.parse_while_block()?))
        }
        else
        {
            (self.parse_block()?, None)
        };

        self.expect_token(Token::EndWhile)?;

        Ok(Instruction::While
        {
            condition: Box::new(condition),
            start_block,
            body,
            blocks: block,
        })
    }

    fn parse_while_block(&mut self) -> Result<Vec<WhileBlock>, String>
    {
        let mut blocks = Vec::new();

        while !matches!(self.peek(), Some(Token::EndWhile))
        {
            let body = self.parse_block()?;

            blocks.push(WhileBlock {
                body,
            });

            self.expect_token(Token::EndBlock)?;
        }

        Ok(blocks)
    }

    fn parse_func_def(&mut self) -> Result<Instruction, String>
    {
        let Some(Token::Identifier(name)) = self.next_token().cloned() else
        {
            return Err("Expected Func name".into());
        };

        self.expect_token(Token::OpenPar)?;

        let mut parameters = Vec::new();

        while !matches!(self.peek(), Some(Token::ClosePar))
        {
            let Some(Token::Identifier(param)) = self.next_token().cloned() else
            {
                return Err("Expected Parameter".into());
            };

            parameters.push(param);

            if matches!(self.peek(), Some(Token::Comma))
            {
                self.next_token();
            }

            else
            {
                break;
            }
        }

        self.expect_token(Token::ClosePar)?;

        self.expect_token(Token::OpenBrack)?; 

        let body = self.parse_block()?;

        self.expect_token(Token::EndFunc)?;

        Ok(Instruction::DefFunc { name, parameters, body }) 
    }

    fn parse_call(&mut self) -> Result<Instruction, String>
    {
        let Some(Token::Identifier(name)) = self.next_token().cloned() else
        {
            return Err("Expected Function name after Call".into());
        };

        self.expect_token(Token::OpenPar)?;

        let mut args = Vec::new();

        while !matches!(self.peek(), Some(Token::ClosePar))
        {
            let arg = self.parse_operand()?;

            args.push(arg);

            if matches!(self.peek(), Some(Token::Comma))
            {
                self.next_token();
            }
            else
            {
                break;
            }
        }

        self.expect_token(Token::ClosePar)?;

        Ok(Instruction::Call(name, args))
    }

    fn parse_block(&mut self) -> Result<Vec<Instruction>, String>
    {
        let mut instructions = Vec::new();

        loop
        {
            match self.tokens.get(self.pos)
            {
                Some(Token::IfElse) | Some(Token::Else) | Some(Token::EndIf) | Some(Token::EndWhile) | Some(Token::EndBlock) | Some(Token::EndFor) | Some(Token::EndFunc) => {
                    break
                },

                Some(_) =>
                {
                    let instruction = self.parse_instruction()?;
                    instructions.push(instruction);
                },

                None =>
                {
                    return Err("Unexpected end Of File Inside Block".into());
                },
            }
        }

        Ok(instructions)
    }
    
    #[allow(non_snake_case)]
    fn parse_instruction(&mut self) -> Result<Instruction, String>
    {
        let token = self.next_token().cloned();

        let instr = match token
        {
            Some(Token::Add) =>
            {
                if matches!(self.tokens.get(self.pos), Some(Token::Ampersand))
                {
                    let name = self.parse_ref()?;
                    self.expect_token(Token::By)?;
                    let b = self.parse_operand()?;
                    Instruction::Mutate(MathOP::Add, name, b)
                }
                else
                {
                    let a = self.parse_operand()?;
                    self.expect_token(Token::To)?;
                    match self.tokens.get(self.pos)
                    {
                        Some(Token::Ampersand) =>
                        {
                            let name = self.parse_ref()?;
                            Instruction::Mutate(MathOP::Add, name, a)
                        },

                        Some(_) =>
                        {
                            let b = self.parse_operand()?;
                            Instruction::Add(a, b)
                        },

                        None =>
                        {
                            return Err("Expected Operand in 'Add'".into());
                        }
                    }
                }
            },

            Some(Token::Sub) =>
            {
                if matches!(self.tokens.get(self.pos), Some(Token::Ampersand))
                {
                    let name = self.parse_ref()?;
                    self.expect_token(Token::From)?;
                    let b = self.parse_operand()?;
                    Instruction::Mutate(MathOP::Sub, name, b)
                }
                else
                {
                    let a = self.parse_operand()?;
                    self.expect_token(Token::From)?;
                    match self.tokens.get(self.pos)
                    {
                        Some(Token::Ampersand) =>
                        {
                            let name = self.parse_ref()?;
                            Instruction::Mutate(MathOP::Sub, name, a)
                        },

                        Some(_) =>
                        {
                            let b = self.parse_operand()?;
                            Instruction::Sub(a, b)
                        },

                        None =>
                        {
                            return Err("Expected Operand in 'sub'".into());
                        }
                    }
                }
            },

            Some(Token::Mul) =>
            {
                if matches!(self.tokens.get(self.pos), Some(Token::Ampersand))
                {
                    let name = self.parse_ref()?;
                    self.expect_token(Token::By)?;
                    let b = self.parse_operand()?;
                    Instruction::Mutate(MathOP::Mul, name, b)
                }

                else
                {
                    let a = self.parse_operand()?;
                    self.expect_token(Token::By)?;

                    match self.tokens.get(self.pos)
                    {
                        Some(Token::Ampersand) =>
                        {
                            let name = self.parse_ref()?;
                            Instruction::Mutate(MathOP::Mul, name, a)
                        },

                        Some(_) =>
                        {
                            let b = self.parse_operand()?;
                            Instruction::Mul(a, b)
                        },

                        None =>
                        {
                            return Err("Expected Operand in 'Mul'".into());
                        },
                    }
                }
            },

            Some(Token::Div) =>
            {
                if matches!(self.tokens.get(self.pos), Some(Token::Ampersand)) 
                {
                    let name = self.parse_ref()?;
                    self.expect_token(Token::By)?;
                    let b = self.parse_operand()?;
                    Instruction::Mutate(MathOP::Div, name, b)
                }

                else
                {
                    let a = self.parse_operand()?;
                    self.expect_token(Token::By)?;

                    match self.tokens.get(self.pos)
                    {
                        Some(Token::Ampersand) =>
                        {
                            let name = self.parse_ref()?;
                            Instruction::Mutate(MathOP::Div, name, a)
                        },

                        Some(_) =>
                        {
                            let b = self.parse_operand()?;
                            Instruction::Div(a, b)
                        },

                        None =>
                        {
                            return Err("Expected Operand in 'Div'".into());
                        },
                    }
                }
            },

            Some(Token::Mod) =>
            {
                if matches!(self.tokens.get(self.pos), Some(Token::Ampersand))
                {
                    let name = self.parse_ref()?;
                    self.expect_token(Token::By)?;
                    let b = self.parse_operand()?;
                    Instruction::Mutate(MathOP::Mod, name, b)
                }

                else
                {
                    let a = self.parse_operand()?;
                    self.expect_token(Token::By)?;

                    match self.tokens.get(self.pos)
                    {
                        Some(Token::Ampersand) =>
                        {
                            let name = self.parse_ref()?;
                            Instruction::Mutate(MathOP::Mod, name, a)
                        },

                        Some(_) =>
                        {
                            let b = self.parse_operand()?;
                            Instruction::Mod(a, b)
                        }

                        None =>
                        {
                            return Err("Expected Operand in 'Mod'".into());
                        },
                    }
                }
            }

            Some(Token::Make) =>
            {
                let Some(Token::Identifier(name)) = self.next_token().cloned() else
                {
                    return Err("Expected variable name after MAKE".into());
                };

                self.expect(Token::Equals)?;

                let value = self.parse_operand()?;

                Instruction::Declare(name, value)
            },

            Some(Token::While) =>
            {
                self.parse_while()?
            },

            Some(Token::For) =>
            {
                self.parse_for()?
            },

            Some(Token::UpdBlkID) =>
            {
                self.expect_token(Token::Equals)?;

                match self.next_token()
                {
                    Some(Token::Number(n)) if *n >= 0 => Instruction::UpdBlkID(*n as usize),
                    Some(Token::Number(_)) => return Err("Block ID Cannot Be A Negative Num".into()),
                    Other => return Err(format!("Expected Block ID Number After '=', Found {:?}", Other)),
                }
            },

            Some(Token::Func) =>
            {
                self.parse_func_def()?
            },

            Some(Token::Call) =>
            {
                self.parse_call()?
            },

            Some(Token::Print) =>
            {
                match self.tokens.get(self.pos)
                {
                    Some(Token::Colon) =>
                    {
                        self.next_token();

                        let expression = match self.next_token()
                        {
                            Some(Token::Add) =>
                            {
                                let (a, b) = self.parse_binary_op(Token::To)?;
                                Instruction::Add(a, b)
                            },

                            Some(Token::Sub) =>
                            {
                                let (a, b) = self.parse_binary_op(Token::From)?;
                                Instruction::Sub(a, b)
                            },

                            Some(Token::Mul) =>
                            {
                                let (a, b) = self.parse_binary_op(Token::By)?;
                                Instruction::Mul(a, b)
                            },

                            Some(Token::Div) =>
                            {
                                let (a, b) = self.parse_binary_op(Token::By)?;
                                Instruction::Div(a, b)
                            },

                            Some(Token::Mod) =>
                            {
                                let (a, b) = self.parse_binary_op(Token::By)?;
                                Instruction::Mod(a, b)
                            },

                            Some(tok @ (Token::Number(_) | Token::Identifier(_) | Token::String(_) | Token::Char(_) | Token::Boolean(_))) =>
                            {
                                let left = match tok
                                {
                                    Token::Number(n) => Operand::Literal(*n),
                                    Token::FNumber(n) => Operand::FLiteral(*n),
                                    Token::Identifier(name) => Operand::Identifier(name.to_string()),
                                    Token::String(text) => Operand::String(text.clone()),
                                    Token::Char(c) => Operand::Char(*c),
                                    Token::Boolean(b) => Operand::Boolean(*b),
                                    _ => unreachable!(),
                                };

                                let comparison = match self.next_token()
                                {
                                    Some(Token::EqualEqual) => Comparison::Equal,
                                    Some(Token::NotEqual) => Comparison::NotEqual,
                                    Some(Token::Greater) => Comparison::Greater,
                                    Some(Token::Less) => Comparison::Less,
                                    Some(Token::GreaterEqual) => Comparison::GreaterEqual,
                                    Some(Token::LessEqual) => Comparison::LessEqual,
                                    _ => return Err("Expected Comparison Operator".into()),
                                };

                                let right = self.parse_operand()?;

                                Instruction::Compare(left, comparison, right)

                            },
                            _ => return Err(format!("Expected Arithmetic Expression").into()),
                        };

                        Instruction::PrintExpression(Box::new(expression))
                    },     
                    _ =>
                    {
                        let value = self.parse_operand()?;
                        Instruction::Print(value)
                    },
                }
            }

            Some(Token::If) =>
            {
                self.parse_if()?
            },

            other => return Err(format!("Unexpected token: {:?}", other)),

        };

        Ok(instr)
    }

    fn parse_condition(&mut self) -> Result<Instruction, String>
    {
        let left = self.parse_operand()?;

        let comparison = match self.next_token()
        {
            Some(Token::EqualEqual) => Comparison::Equal,
            Some(Token::NotEqual) => Comparison::NotEqual,
            Some(Token::Greater) => Comparison::Greater,
            Some(Token::Less) => Comparison::Less,
            Some(Token::GreaterEqual) => Comparison::GreaterEqual,
            Some(Token::LessEqual) => Comparison::LessEqual,
            _ => return Err("Expected Comparison Operator".into()),
        };

        let right = self.parse_operand()?;

        Ok(Instruction::Compare(left, comparison, right)) 
    }

    fn parse_if(&mut self) -> Result<Instruction, String>
    {
        let mut branch = Vec::new();

        let condition = self.parse_condition()?;

        self.expect_token(Token::OpenBrack)?;
        
        let body = self.parse_block()?;

        branch.push(IfBranch{condition: Box::new(condition), body});

        while matches!(self.tokens.get(self.pos), Some(Token::IfElse))
        {
            self.next_token();

            let condition = self.parse_condition()?;

            self.expect_token(Token::OpenBrack)?;

            let body = self.parse_block()?;

            branch.push(IfBranch {condition: Box::new(condition), body});
        }

        //ELSE IS MANDATORY SYNTAX
        self.expect_token(Token::Else)?;
        self.expect_token(Token::Arrow)?;

        let else_body = self.parse_block()?;

        self.expect_token(Token::EndIf)?;

        Ok(Instruction::If{branch, else_body,})
    }
}

pub fn parse(tokens: Vec<Token>) -> Result<Vec<Instruction>, String>
{     
    let mut parser = Parser
    {
        tokens: tokens,

        pos: 0,
    };

    let mut instructions = Vec::new();

    while parser.pos < parser.tokens.len()
    {
        let instr = parser.parse_instruction()?;

        instructions.push(instr);
    }

    Ok(instructions)

}
