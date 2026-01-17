use std::collections::HashMap;
use crate::lib_types::{Table, Row, Column, Value};
use crate::parser::Command;

pub struct Database {
    pub tables: HashMap<String, Table>,
}

impl Database {
    pub fn new() -> Self {
        Database { tables: HashMap::new() }
    }

    pub fn execute(&mut self, cmd: Command) -> Result<String, String> {
        match cmd {
            Command::CreateTable { name, columns } => {
                if self.tables.contains_key(&name) {
                    return Err(format!("Table {} already exists", name));
                }
                let cols: Vec<Column> = columns.iter().map(|(n, t)| {
                    let is_primary = t.to_uppercase().contains("PRIMARY");
                    Column { 
                        name: n.clone(), 
                        is_primary, 
                        is_unique: is_primary   
                    }
                }).collect();
                
                let table = Table::new(name.clone(), cols);
                self.tables.insert(name, table);
                Ok("Table created".to_string())
            }
            Command::Insert { table, values } => {
                let t = self.tables.get_mut(&table).ok_or(format!("Table {} not found", table))?;
                if values.len() != t.columns.len() {
                    return Err("Column count mismatch".to_string());
                }

                // Check Primary/Unique Key Constraints
                for (i, col) in t.columns.iter().enumerate() {
                    if col.is_primary {
                        let val = &values[i];
                        if t.primary_index.contains_key(val) {
                            return Err(format!("Primary key violation on column {}", col.name));
                        }
                    }
                }

                // Insert and Update Index
                let row_idx = t.rows.len();
                t.rows.push(Row { values: values.clone() });
                
                for (i, col) in t.columns.iter().enumerate() {
                    if col.is_primary {
                        t.primary_index.insert(values[i].clone(), row_idx);
                    }
                }
                
                Ok("Row inserted".to_string())
            }
            Command::Select { table, columns: _, join } => {
                // If generic SELECT
                if join.is_none() {
                     let t = self.tables.get(&table).ok_or(format!("Table {} not found", table))?;
                     let mut output = String::new();
                     for row in &t.rows {
                         output.push_str(&format!("{:?}\n", row.values));
                     }
                     if output.is_empty() { Ok("No rows".to_string()) } else { Ok(output) }
                } else {
                    // Handle JOIN
                    let (join_table, left_col, right_col) = join.unwrap();
                    let t1 = self.tables.get(&table).ok_or(format!("Table {} not found", table))?;
                    let t2 = self.tables.get(&join_table).ok_or(format!("Table {} not found", join_table))?;

                    let t1_idx = t1.columns.iter().position(|c| c.name == left_col).ok_or(format!("Col {} not found in {}", left_col, table))?;
                    let t2_idx = t2.columns.iter().position(|c| c.name == right_col).ok_or(format!("Col {} not found in {}", right_col, join_table))?;

                    let mut output = String::new();
                    // Nested Loop Join
                    for r1 in &t1.rows {
                        for r2 in &t2.rows {
                             if r1.values[t1_idx] == r2.values[t2_idx] {
                                 // Match found!
                                 let mut merged = r1.values.clone();
                                 merged.extend(r2.values.clone());
                                 output.push_str(&format!("{:?}\n", merged));
                             }
                        }
                    }
                    if output.is_empty() { Ok("No rows (Joined)".to_string()) } else { Ok(output) }
                }
            }
            Command::Delete { table, where_col, where_val } => {
                let t = self.tables.get_mut(&table).ok_or(format!("Table {} not found", table))?;
                let col_idx = t.columns.iter().position(|c| c.name == where_col).ok_or(format!("Col {} not found", where_col))?;
                
                let initial_len = t.rows.len();
                t.rows.retain(|row| row.values[col_idx] != where_val);
                let deleted_count = initial_len - t.rows.len();
                
                // Rebuild indices (Expensive but safe)
                t.primary_index.clear();
                for (r_i, row) in t.rows.iter().enumerate() {
                    for (c_i, col) in t.columns.iter().enumerate() {
                        if col.is_primary {
                            t.primary_index.insert(row.values[c_i].clone(), r_i);
                        }
                    }
                }
                
                Ok(format!("Deleted {} rows", deleted_count))
            }
            Command::Update { table, set_col, set_val, where_col, where_val } => {
                let t = self.tables.get_mut(&table).ok_or(format!("Table {} not found", table))?;
                let set_idx = t.columns.iter().position(|c| c.name == set_col).ok_or(format!("Col {} not found", set_col))?;
                let where_idx = t.columns.iter().position(|c| c.name == where_col).ok_or(format!("Col {} not found", where_col))?;
                
                let mut update_count = 0;
                for row in t.rows.iter_mut() {
                    if row.values[where_idx] == where_val {
                        row.values[set_idx] = set_val.clone();
                        update_count += 1;
                    }
                }
                // Note: If updating Primary Key, we must rebuild index. 
                // For simplicity assuming we aren't updating PKs freely without validation logic. 
                // But let's rebuild to be safe.
                t.primary_index.clear();
                for (r_i, row) in t.rows.iter().enumerate() {
                    for (c_i, col) in t.columns.iter().enumerate() {
                        if col.is_primary {
                            t.primary_index.insert(row.values[c_i].clone(), r_i);
                        }
                    }
                }

                Ok(format!("Updated {} rows", update_count))
            }
        }
    }
}
