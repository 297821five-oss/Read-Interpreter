use crate::ast::{Instruction, Operand, Comparison, Value, MathOP, Function};
use std::collections::HashMap;

pub enum ControlFlow
{
    None,
    SwitchBlock(usize),
}

fn resolve_operand(operand: Operand, variables: &HashMap<String, Value>) -> Result<Value, String>
{
    match operand
    {
        Operand::Literal(num) =>
        {
            Ok(Value::Integer(num))
        },

        Operand::FLiteral(num) =>
        {
            Ok(Value::Float(num))
        },

        Operand::Identifier(name) =>
        {
           Ok(variables.get(&name).clone().ok_or_else(|| format!("?UNDEF'D VAR -> {} <-", name))?.clone())
        },

        Operand::String(text) =>
        {
            Ok(Value::String(text))
        },

        Operand::Char(character) =>
        {
            Ok(Value::Char(character))
        },

        Operand::Boolean(value) =>
        {
            Ok(Value::Boolean(value))
        },
    }  
}

fn eval_math<F, FF>(a: Operand, b: Operand, variables: &HashMap<String, Value>, op: F, fop: FF) -> Result<Value, String>
where
    F: FnOnce(i32, i32) -> Result<i32, String>,
    FF: FnOnce(f32, f32) -> Result<f32, String>,
{
    match(resolve_operand(a, variables)?, resolve_operand(b, variables)?)
    {
        (Value::Integer(a), Value::Integer(b)) => Ok(Value::Integer(op(a, b)?)),
        (Value::Float(a), Value::Float(b)) => Ok(Value::Float(fop(a, b)?)),
        _ => Err("?TYPE MISMATCH ERR".into()),
    }
}

fn evaluate_expression(instruction: Instruction, variables: &HashMap<String, Value>) -> Result<Value, String>
{
    match instruction
    {
        Instruction::Add(a, b) => eval_math(a, b, variables, |a, b| Ok(a + b), |a, b| Ok(a + b)),
        Instruction::Sub(a, b) => eval_math(a, b, variables, |a, b| Ok(b - a), |a, b| Ok(a - b)),
        Instruction::Mul(a, b) => eval_math(a, b, variables, |a, b| Ok(a * b), |a, b| Ok(a * b)),
        Instruction::Div(a, b) => eval_math(a, b, variables, |a, b|
        { if b == 0 { return Err("Cannot Do Division By 0")?; } else{ Ok(a / b)}},
        |a, b| { if b == 0.0 { return Err("Cannot Do Division By 0")?; } else{ Ok(a / b)}}),

        Instruction::Mod(a, b) => eval_math(a, b, variables, |a, b|
        { if b == 0 { return Err("Cannot Do Division By 0")?; } else{ Ok(a % b)}},
        |a, b| { if b == 0.0 { return Err("Cannot Do Division By 0")?; } else{ Ok(a % b)}}),

        Instruction::Compare(left, comparison, right) =>
        {
            let left = resolve_operand(left, variables)?;
            let right = resolve_operand(right, variables)?;

            match(left, comparison, right)
            {
                (Value::Integer(a), Comparison::Equal, Value::Integer(b)) =>
                    Ok(Value::Boolean(a == b)),

                (Value::Integer(a), Comparison::NotEqual, Value::Integer(b)) =>
                    Ok(Value::Boolean(a != b)),

                (Value::Integer(a), Comparison::Greater, Value::Integer(b)) =>
                    Ok(Value::Boolean(a > b)),

                (Value::Integer(a), Comparison::Less, Value::Integer(b)) =>
                    Ok(Value::Boolean(a < b)),

                (Value::Integer(a), Comparison::GreaterEqual, Value::Integer(b)) =>
                    Ok(Value::Boolean(a >= b)),

                (Value::Integer(a), Comparison::LessEqual, Value::Integer(b)) =>
                    Ok(Value::Boolean(a <= b)),

                (Value::Float(a), Comparison::Equal, Value::Float(b)) =>
                    Ok(Value::Boolean(a == b)),

                (Value::Float(a), Comparison::NotEqual, Value::Float(b)) =>
                    Ok(Value::Boolean(a != b)),

                (Value::Float(a), Comparison::Greater, Value::Float(b)) =>
                    Ok(Value::Boolean(a > b)),

                (Value::Float(a), Comparison::Less, Value::Float(b)) =>
                    Ok(Value::Boolean(a < b)),

                (Value::Float(a), Comparison::GreaterEqual, Value::Float(b)) =>
                    Ok(Value::Boolean(a >= b)),

                (Value::Float(a), Comparison::LessEqual, Value::Float(b)) =>
                    Ok(Value::Boolean(a <= b)),
                
                _ => Err("INVALID TYPE COMPARISON".into()),
            }
        },
        
        _ =>
        {
            Err("Instruction Is Not An Expression".into())
        },
    }
}

fn print_value(value: Value)
{
    match value
    {
        Value::Integer(num) => println!("{}", num),
        Value::Float(num) => println!("{}", num),
        Value::String(text) => println!("{}", text),
        Value::Char(character) => println!("{}", character),
        Value::Boolean(value) => println!("{}", value),
    }
}

pub fn execute(instructions: Vec<Instruction>) -> Result<(), String>
{
    let mut variables: HashMap<String, Value> = HashMap::new();
    let mut funcvars: HashMap<String, Function> = HashMap::new();

    match execute_block(instructions, &mut funcvars, &mut variables)?
    {
        ControlFlow::None => Ok(()),
        ControlFlow::SwitchBlock(_) => Err("UpdBlkID Can Only Be Used Inside A Multi-Block While Loop".into()),
    }
}

#[allow(non_snake_case)]
pub fn execute_block(instructions: Vec<Instruction>, funcvars: &mut HashMap<String, Function>, variables: &mut HashMap<String, Value>) -> Result<ControlFlow, String>
{
    for instr in instructions
    {
        match instr
        {
            Instruction::Add(_, _)
            | Instruction::Sub(_, _)
            | Instruction::Mul(_, _)
            | Instruction::Div(_, _)
            | Instruction::Mod(_, _) =>
            {
                let _result = evaluate_expression(instr, &variables)?;
            },

            Instruction::Declare(name, value) =>
            {
                let value = resolve_operand(value, &variables)?;

                variables.insert(name, value);
            },

            Instruction::DefFunc { name, parameters, body } =>
            {
                funcvars.insert(name, Function { parameters, body });
            }

            Instruction::Call(name, args) =>
            {
                let func = funcvars.get(&name).ok_or_else(|| format!("UNDEF'D FUNC -> {} <-", name))?;

                if args.len() != func.parameters.len()
                {
                    return Err(format!("Expected {} args. Found {}", func.parameters.len(), args.len()));
                }

                let mut local_vars: HashMap<String, Value> = HashMap::new();

                for(param, args) in func.parameters.iter().zip(args)
                {
                    let val = resolve_operand(args, variables)?;

                    local_vars.insert(param.clone(), val);
                }
                execute_block(func.body.clone(), funcvars, &mut local_vars)?;
            }

            Instruction::Print(value) =>
            {
                print_value(resolve_operand(value, &variables)?); 
            },

            Instruction::Mutate(MathOP, name, amount) => 
            {

                let amount = resolve_operand(amount, &variables)?;

                match(amount, variables.get_mut(&name))
                {
                    (Value::Integer(amount), Some(Value::Integer(current))) =>
                    {
                        match MathOP
                        {
                            MathOP::Add => *current += amount,
                            MathOP::Sub => *current -= amount,
                            MathOP::Mul => *current *= amount,
                            MathOP::Div =>
                            {
                                if amount == 0
                                {
                                    return Err("Cannot Do Division By 0".into());
                                }

                                *current /= amount;
                            },
                            MathOP::Mod =>
                            {
                                if amount == 0
                                {
                                    return Err("Cannot Do Division By 0".into());
                                }

                                *current %= amount;
                            },
                        }
                    },

                    
                    (Value::Float(amount), Some(Value::Float(current))) =>
                    {
                        match MathOP
                        {
                            MathOP::Add => *current += amount,
                            MathOP::Sub => *current -= amount,
                            MathOP::Mul => *current *= amount,
                            MathOP::Div =>
                            {
                                if amount == 0.0
                                {
                                    return Err("Cannot Do Divion By 0".into());
                                }

                                *current /= amount;
                            },

                            MathOP::Mod =>
                            {
                                if amount == 0.0
                                {
                                    return Err("Cannot Do Division By 0".into());
                                }

                                *current %= amount;
                            },
                        }
                    }

                    (Value::Integer(_), None) =>
                    {
                        return Err(format!("?UNDEF'D VAR -> {} <-", name));
                    },

                    (Value::Float(_), None) =>
                    {
                        return Err(format!("?UNDEF'D VAR -> {} <-", name));
                    },

                    _ => { return Err("?TYPE MISMATCH ERR".into()); },
                }
            },

            Instruction::PrintExpression(expression) =>
            {
                print_value(evaluate_expression(*expression, &variables)?);
            },

            Instruction::Compare(_, _, _) =>
            {
                return Err("Comparisons Can Not Be Used As Standalone Instructions".into());
            },

            Instruction::If { branch, else_body } =>
            {
                let mut matched = false;

                for branch in branch
                {
                    let result = evaluate_expression(*branch.condition, &variables)?;

                    if matches!(result, Value::Boolean(true))
                    {
                        if let ControlFlow::SwitchBlock(id) = execute_block(branch.body, funcvars, &mut *variables)?
                        {
                            return Ok(ControlFlow::SwitchBlock(id));
                        }

                        matched = true;
                        break;
                    }
                }

                if !matched
                {
                    if let ControlFlow::SwitchBlock(id) = execute_block(else_body, funcvars, &mut *variables)?
                    {
                        return Ok(ControlFlow::SwitchBlock(id));
                    }
                }
            },

            Instruction::UpdBlkID(new_id) =>
            {
                return Ok(ControlFlow::SwitchBlock(new_id))
            }

            Instruction::While { condition, body, blocks, start_block } =>
            {
                match (blocks, start_block)
                {
                    (None, None) =>
                    {
                        loop
                        {
                            let result = evaluate_expression(
                            (*condition).clone(),
                            variables
                            )?;

                            match result
                            {
                                Value::Boolean(true) =>
                                {
                                    if let ControlFlow::SwitchBlock(_) = execute_block(body.clone(), funcvars, variables)?
                                    {
                                        return Err("Cannot Use UpdBlkID In A Single Block While Loop".into());
                                    }
                                },

                                Value::Boolean(false) => break,
                        
                                _ => return Err("While Condition MUST be Boolean".into()),
                            }
                        }
                    }

                    (Some(blocks), Some(start_block)) =>
                    {
                        let mut current_block = start_block;

                        loop
                        {
                            let result = evaluate_expression(
                            (*condition).clone(),
                            variables
                            )?;

                            match result
                            {
                                Value::Boolean(true) =>
                                {
                                    let block = blocks.get(current_block).ok_or("While Block INDEX out of Range")?;
                                    if let ControlFlow::SwitchBlock(new_id) = execute_block(block.body.clone(), funcvars, variables)?
                                    {
                                        if new_id >= blocks.len()
                                        {
                                            return Err("While Block INDEX Out Of Range".into());
                                        }
                                        current_block = new_id;
                                    };
                                },

                                Value::Boolean(false) => break,

                                _ => return Err("While Condition Must Be Boolean".into()),
                            }
                        }
                    }
                    _ => return Err("INVALID BLOCK STACK".into()),
                }
            }

            Instruction::For { init, condition, step, body } =>
            {
                execute_block(vec![*init], funcvars, variables)?;

                while matches!(evaluate_expression(*condition.clone(), variables)?, Value::Boolean(true))
                {
                    execute_block(body.clone(), funcvars, variables)?;
                    execute_block(vec![*step.clone()], funcvars, variables)?;
                }
            } 
        }
    }
    Ok(ControlFlow::None)
}
