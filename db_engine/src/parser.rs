use crate::lib_types::Value;

#[derive(Debug, PartialEq)]
pub enum Command {
    CreateTable { name: String, columns: Vec<(String, String)> }, // (name, type)
    Insert { table: String, values: Vec<Value> },
    Select { 
        table: String, 
        columns: Vec<String>,
        join: Option<(String, String, String)>, // (joined_table, left_col, right_col)
    }, 
    Delete {
        table: String,
        where_col: String,
        where_val: Value,
    },
    Update {
        table: String,
        set_col: String,
        set_val: Value,
        where_col: String,
        where_val: Value,
    }
}

pub fn parse(input: &str) -> Result<Command, String> {
    // Custom tokenizer to handle quoted strings with spaces
    let tokens = tokenize(input);
    if tokens.is_empty() { return Err("Empty command".to_string()); }

    // Borrow tokens as slice of &str for helper functions
    let token_refs: Vec<&str> = tokens.iter().map(|s| s.as_str()).collect();

    match token_refs[0].to_uppercase().as_str() {
        "CREATE" => parse_create(&token_refs),
        "INSERT" => parse_insert(&token_refs),
        "SELECT" => parse_select(&token_refs),
        "DELETE" => parse_delete(&token_refs),
        "UPDATE" => parse_update(&token_refs),
        _ => Err(format!("Unknown command: {}", token_refs[0])),
    }
}

// Robust tokenizer: respects "quoted strings" and treats ( ) , = as separate tokens
fn tokenize(input: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut current_token = String::new();
    let mut in_quote = false;
    let mut quote_char = ' ';

    let chars: Vec<char> = input.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        
        if in_quote {
            current_token.push(c);
            if c == quote_char {
                in_quote = false;
                tokens.push(current_token.clone());
                current_token.clear();
            }
        } else {
            match c {
                // Quotes start a token
                '"' | '\'' => {
                    if !current_token.is_empty() {
                         tokens.push(current_token.clone());
                         current_token.clear();
                    }
                    in_quote = true;
                    quote_char = c;
                    current_token.push(c);
                },
                // Delimiters
                '(' | ')' | ',' | '=' => {
                     if !current_token.is_empty() {
                         tokens.push(current_token.clone());
                         current_token.clear();
                    }
                    tokens.push(c.to_string());
                },
                // Whitespace
                c if c.is_whitespace() => {
                    if !current_token.is_empty() {
                         tokens.push(current_token.clone());
                         current_token.clear();
                    }
                },
                // Normal chars
                _ => current_token.push(c),
            }
        }
        i += 1;
    }
    
    // Push last token if any
    if !current_token.is_empty() {
        tokens.push(current_token);
    }
    
    tokens
}

fn parse_create(tokens: &[&str]) -> Result<Command, String> {
    if tokens.len() < 4 || tokens[1].to_uppercase() != "TABLE" {
        return Err("Syntax error: CREATE TABLE <name> ...".to_string());
    }
    let table_name = tokens[2].to_string();
    let mut columns = Vec::new();
    
    let mut i = 4;
    while i < tokens.len() {
        let token = tokens[i];
        if token == ")" { break; }
        if token == "," { i += 1; continue; }
        
        if i + 1 >= tokens.len() { return Err("Incomplete column definition".to_string()); }
        let col_name = tokens[i].to_string();
        let col_type = tokens[i+1].to_string(); // e.g., "INT" or "INT PRIMARY"
        
        // Handle "PRIMARY KEY" (simplistic: just look for PRIMARY)
        let full_type = if i + 2 < tokens.len() && tokens[i+2].to_uppercase() == "PRIMARY" {
             i += 1; // Skip checking next
             format!("{} PRIMARY", col_type)
        } else {
            col_type
        };

        columns.push((col_name, full_type));
        i += 2;
    }
    
    Ok(Command::CreateTable { name: table_name, columns })
}

fn parse_insert(tokens: &[&str]) -> Result<Command, String> {
    if tokens.len() < 6 || tokens[1].to_uppercase() != "INTO" || tokens[3].to_uppercase() != "VALUES" {
        return Err("Syntax error: INSERT INTO <name> VALUES ...".to_string());
    }
    let table_name = tokens[2].to_string();
    let mut values = Vec::new();
    
    let mut i = 5;
    while i < tokens.len() {
        let token = tokens[i];
        if token == ")" { break; }
        if token == "," { i += 1; continue; }
        
        values.push(parse_value(token));
        i += 1;
    }
    
    Ok(Command::Insert { table: table_name, values })
}

fn parse_select(tokens: &[&str]) -> Result<Command, String> {
    let from_index = tokens.iter().position(|&t| t.to_uppercase() == "FROM")
        .ok_or("Syntax error: missing FROM")?;
        
    let table_name = tokens.get(from_index + 1)
        .ok_or("Syntax error: missing table name")?
        .to_string();
        
    let mut columns = Vec::new();
    for i in 1..from_index {
        let t = tokens[i];
        if t == "," || t == "*" { continue; }
        columns.push(t.to_string());
    }

    // Check for JOIN
    let mut join = None;
    if let Some(join_index) = tokens.iter().position(|&t| t.to_uppercase() == "JOIN") {
        // SELECT * FROM t1 JOIN t2 ON t1.id = t2.id
        if join_index < from_index { return Err("JOIN must be after FROM".to_string()); }
        
        let joined_table = tokens.get(join_index + 1).ok_or("Missing JOIN table")?.to_string();
        
        let on_index = tokens.iter().position(|&t| t.to_uppercase() == "ON").ok_or("Missing ON clause")?;
        // Expect: t1.col = t2.col
        // parsing t1.col is hard if we split by dot, but our tokenizer doesn't split by dot.
        // So tokens[on_index+1] should be "t1.col" (if no spaces) or we assume simple col names.
        
        let left_op = tokens.get(on_index + 1).ok_or("Missing ON condition")?.to_string();
        let _equals = tokens.get(on_index + 2).ok_or("Missing =")?;
        let right_op = tokens.get(on_index + 3).ok_or("Missing right operand")?.to_string();
        
        join = Some((joined_table, left_op, right_op));
    }
    
    Ok(Command::Select { table: table_name, columns, join })
}

fn parse_delete(tokens: &[&str]) -> Result<Command, String> {
    // DELETE FROM table WHERE col = val
    if tokens.len() < 7 || tokens[1].to_uppercase() != "FROM" || tokens[3].to_uppercase() != "WHERE" {
        return Err("Syntax error: DELETE FROM <table> WHERE <col> = <val>".to_string());
    }
    let table = tokens[2].to_string();
    let col = tokens[4].to_string();
    let val_token = tokens[6]; // Skip '=' at 5
    
    Ok(Command::Delete { 
        table, 
        where_col: col, 
        where_val: parse_value(val_token) 
    })
}

fn parse_update(tokens: &[&str]) -> Result<Command, String> {
    // UPDATE table SET col = val WHERE col = val
    if tokens.len() < 11 || tokens[2].to_uppercase() != "SET" || tokens[6].to_uppercase() != "WHERE" {
        return Err("Syntax error: UPDATE <table> SET <col> = <val> WHERE <col> = <val>".to_string());
    }
    let table = tokens[1].to_string();
    let set_col = tokens[3].to_string();
    let set_val = parse_value(tokens[5]);
    let where_col = tokens[7].to_string();
    let where_val = parse_value(tokens[9]);
    
    Ok(Command::Update {
        table,
        set_col,
        set_val,
        where_col,
        where_val
    })
}

fn parse_value(token: &str) -> Value {
    if let Ok(n) = token.parse::<i64>() {
        Value::Int(n)
    } else if token == "TRUE" || token == "FALSE" {
         Value::Bool(token == "TRUE")
    } else {
        Value::Text(token.trim_matches('\"').trim_matches('\'').to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_create() {
        let cmd = parse("CREATE TABLE users ( id INT PRIMARY , name TEXT )").unwrap();
        match cmd {
            Command::CreateTable { name, columns } => {
                assert_eq!(name, "users");
                assert_eq!(columns.len(), 2);
                assert_eq!(columns[0], ("id".to_string(), "INT PRIMARY".to_string()));
            },
            _ => panic!("Wrong type"),
        }
    }

    #[test]
    fn test_parse_insert() {
        let cmd = parse("INSERT INTO users VALUES ( 1 , 'Alice' )").unwrap();
        match cmd {
            Command::Insert { table, values } => {
                assert_eq!(table, "users");
                assert_eq!(values[0], Value::Int(1));
                assert_eq!(values[1], Value::Text("Alice".to_string()));
            },
            _ => panic!("Wrong type"),
        }
    }
    
    #[test]
    fn test_parse_select() {
        let cmd = parse("SELECT * FROM users").unwrap();
        match cmd {
            Command::Select { table, .. } => assert_eq!(table, "users"),
            _ => panic!("Wrong type"),
        }
    }
}
