#[derive(Debug, PartialEq, Clone)]
pub enum Token
{
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    To,
    From,
    By,
    Make,
    Equals,
    Number(i32),
    FNumber(f32),
    Identifier(String),
    Print,
    String(String),
    Char(char),
    Boolean(bool),
    Ampersand,
    Colon,
    EqualEqual,
    NotEqual,
    Greater,
    Less,
    GreaterEqual,
    LessEqual,
    If,
    IfElse,
    EndIf,
    Else,
    OpenBrack,
    Arrow,
    While,
    EndWhile,
    EndBlock,
    UpdBlkID,
    For,
    EndFor,
    Func,
    EndFunc,
    Call,
    OpenPar,
    ClosePar,
    Comma,
}

pub fn keywords(input: &str) -> Result<Vec<Token>, String>
{
    let mut tokens = Vec::new();

    let mut chars = input.chars().peekable();

    while let Some(&ch) = chars.peek()
    {
        if ch.is_whitespace()
        {
            chars.next();
            continue;
        }

        if ch == '"'
        {
            chars.next();
   
            let mut string = String::new();
            let mut closed = false;
             
        while let Some(c) = chars.next()
        {
            if c == '"'
            {
                closed = true;
                break;
            }

            string.push(c);
        }

        if !closed
        {
            return Err("Unterminated String Literal".into());
        }

        tokens.push(Token::String(string));
        continue;
        }
    

        if ch == '\''
        {
            chars.next();

            let character = chars.next().ok_or("Missing character".to_string())?;

            if chars.next() != Some('\'')
            {
                return Err("Expected Closing Character Quote".into());
            }

            tokens.push(Token::Char(character));
            continue;
        }

        if ch == '&'
        {
            chars.next();
            tokens.push(Token::Ampersand);
            continue;
        }

        if ch == ':'
        {
            chars.next();
            tokens.push(Token::Colon);
            continue;
        }

        if ch == '['
        {
            chars.next();
            tokens.push(Token::OpenBrack);
            continue;
        }

        if ch == '('
        {
            chars.next();
            tokens.push(Token::OpenPar);
            continue;
        }

        if ch == ')'
        {
            chars.next();
            tokens.push(Token::ClosePar);
            continue;
        }

        if ch == ','
        {
            chars.next();
            tokens.push(Token::Comma);
            continue;
        }

        if ch == '#'
        {
            while let Some(&c) = chars.peek()
            {
                if c == '\n'
                {
                    break;
                }

                chars.next();
            }
            continue;
        }

        if ch == '-' && chars.clone().nth(1) == Some('>')
        {
            chars.next();
            chars.next();
            tokens.push(Token::Arrow);
            continue;
        }

        let mut word = String::new();

        while let Some(&c) = chars.peek()
        {
            if c.is_whitespace() || matches!(c, '&' | '(' | ')' | ',' | '[' | ':')
            {
                break;
            }

            word.push(c);
            chars.next();
        }

        match word.as_str()
        {
            "Add" => tokens.push(Token::Add),
            "Sub" => tokens.push(Token::Sub),
            "Mul" => tokens.push(Token::Mul),
            "Div" => tokens.push(Token::Div),
            "Mod" => tokens.push(Token::Mod),
            "to" => tokens.push(Token::To),
            "from" => tokens.push(Token::From), "by" => tokens.push(Token::By),
            "Make" => tokens.push(Token::Make),
            "=" => tokens.push(Token::Equals),
            "Print" => tokens.push(Token::Print),
            "&" => tokens.push(Token::Ampersand),
            "==" => tokens.push(Token::EqualEqual),
            "=/=" => tokens.push(Token::NotEqual),
            ">" => tokens.push(Token::Greater),
            "<" => tokens.push(Token::Less),
            ">=" => tokens.push(Token::GreaterEqual),
            "<=" => tokens.push(Token::LessEqual),
            "true" => tokens.push(Token::Boolean(true)),
            "false" => tokens.push(Token::Boolean(false)),
            "If" => tokens.push(Token::If),
            "EndIf" => tokens.push(Token::EndIf),
            "Else" => tokens.push(Token::Else),
            "IfElse" => tokens.push(Token::IfElse),
            "While" => tokens.push(Token::While),
            "EndWhile" => tokens.push(Token::EndWhile),
            "EndBlock" => tokens.push(Token::EndBlock),
            "UpdBlkID" => tokens.push(Token::UpdBlkID),
            "For" => tokens.push(Token::For),
            "EndFor" => tokens.push(Token::EndFor),
            "Function" => tokens.push(Token::Func),
            "EndFunc" => tokens.push(Token::EndFunc),
            "Call" => tokens.push(Token::Call),
            _ => 
            {
                if let Ok(number) = word.parse::<i32>()
                {
                    tokens.push(Token::Number(number));
                }
                else if let Ok(number) = word.parse::<f32>()
                {
                    tokens.push(Token::FNumber(number as f32));
                }
                else
                {
                    tokens.push(Token::Identifier(word.to_string()));
                }
            },
        }
    }
    Ok(tokens)
}
