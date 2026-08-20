use crate::helper_functions::*;

#[derive(Debug, PartialEq)]
enum Token{
    Var(char),
    Not,
    Or,
    And,
    Lparen,
    Rparen,
}

#[derive(Debug)]
enum Operators {
    Var(char),
    Not(Box<Operators>),
    Or(Box<Operators>, Box<Operators>),
    And(Box<Operators>, Box<Operators>),
}

pub fn logical_parser() {
    let input: String = get_input_string("insert expression: ");
    let mut tokens: Vec<Token> = Vec::new();

    for operator in input.chars() {
        match operator {
            '!' => tokens.push(Token::Not),
            'v' => tokens.push(Token::Or),
            '&' => tokens.push(Token::And),
            '(' => tokens.push(Token::Lparen),
            ')' => tokens.push(Token::Rparen),
            _ if operator.is_alphabetic() => tokens.push(Token::Var(operator)),
            _ => {},
            //Converts chars into tokens (Enum types) which is then inserted into a vec.
        }
    }

    let mut position: usize = 0;
    let tree = parse_or(&tokens, &mut position);
    let output = eval(&tree); 
}

fn parse_or(tokens: &Vec<Token>, position: &mut usize) -> Operators {
    let mut left_var = parse_and(tokens, position); 
    //The vec and counter needs to travel through all the functions first ~
    //in-order of precedence. Highest priority is at the bottom of the call ~
    //It falls all the way down to the highest priority operations until it ~
    //Gets captured by an operator. If it doesn't it gets bounced all the way ~

        while *position < tokens.len() && tokens[*position] == Token::Or {
            *position += 1;
            let right_var = parse_and(tokens, position);
            left_var = Operators::Or(Box::new(left_var), Box::new(right_var));
            //While the type is Token::Or add 1 to position then call the ~
            //higher priority operation to pass on the new token and position ~
            //shadow left_var with the approriate operation type.
        }

    left_var
}

fn parse_and(tokens: &Vec<Token>, position: &mut usize) -> Operators {
    let mut left_var = parse_not(tokens, position);

        while *position < tokens.len() && tokens[*position] == Token::And {
            *position += 1;
            let right_var = parse_not(tokens, position);
            left_var = Operators::And(Box::new(left_var), Box::new(right_var));
        }

    left_var
}

fn parse_not(tokens: &Vec<Token>, position: &mut usize) -> Operators {
    let mut left_var = parse_var(tokens, position);

    while *position < tokens.len() && tokens[*position] == Token::Not {
        *position += 1;
        let right_var = parse_var(tokens, position);
        left_var = Operators::Not(Box::new(right_var));
    }

    left_var
}

fn parse_var(tokens: &Vec<Token>, position: &mut usize) -> Operators {
    
}

fn eval(tree: &Operators) -> bool {

}
