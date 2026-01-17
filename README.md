# Mini RDBMS (Rust) & TaskMaster Demo

> A custom-built, in-memory SQL database engine written in **Rust**, demonstrated with a modern **Node.js** web application.

---

## 🏗 Architecture

The system follows a classic **Client-Server** architecture, where the Rust engine acts as the database server and the Node.js app acts as the client.

```ascii
+-----------------------+              +-----------------------+
|   Browser (Client)    |              |   Web App (Node.js)   |
|                       |   HTTP/JSON  |                       |
|  [ HTML / JS / CSS ]  | <----------> |  [ Express Proxy ]    |
|                       |              |                       |
+-----------------------+              +-----------+-----------+
                                                   |
                                                   | HTTP POST /query
                                                   | (Raw SQL String)
                                                   v
                                       +-----------------------+
                                       |  DB Engine (Rust)     |
                                       |                       |
                                       |  [ Axum HTTP Server ] |
                                       |          |            |
                                       |    [ SQL Parser ]     |
                                       |          |            |
                                       |   [ Execution Eng ]   |
                                       |          |            |
                                       |    [ HashMap Storage ]|
                                       +-----------------------+
```

## 🧩 How It Works Internally

### 1. The Parser (`parser.rs`)
Instead of using a heavyweight parser generator (like ANTLR) or regex, the engine uses a handwritten **Recursive Descent Parser**.
*   **Tokenization**: Splits the raw input string by spaces (normalizing parentheses and commas first).
*   **AST Construction**: Matches keywords (`SELECT`, `INSERT`) to build a strongly-typed `Command` Enum.
    *   *Example*: `INSERT INTO tasks...` becomes `Command::Insert { table: "tasks", values: [...] }`.

### 2. The Execution Engine (`engine.rs`)
The heart of the database. It takes a `Command` and executes it against the in-memory data structures.
*   **Storage**: Tables are stored as `HashMap<String, Table>`.
*   **Indexing**: 
    *   Primary Keys are indexed using a `HashMap<Value, usize>` (mapping value -> row index).
    *   This allows **O(1)** violation checks for duplicate IDs.
*   **Joins**: Implements a **Nested Loop Join** algorithm. It iterates through every row of Table A and finds matching rows in Table B.

### 3. The Network Layer (`main.rs`)
Built using **Axum** and **Tokio**. It exposes a single endpoint:
*   `POST /query`: Accepts a JSON body `{ "query": "SELECT..." }` and returns the result as a string.

---

## 🧪 Testing

I have included unit tests for the core SQL parser.

To run them:
1.  **Stop the database server** (Ctrl+C).
2.  Run:
    ```powershell
    cargo test
    ```

It verifies `CREATE`, `INSERT`, and `SELECT` parsing logic.

---

## 📁 Project Structure

```
mini-rdbms/
├── db_engine/           # Rust Database Source
│   ├── src/
│   │   ├── main.rs      # HTTP Server
│   │   ├── engine.rs    # HashMaps & Join Logic
│   │   ├── parser.rs    # Handwritten SQL Parser
│   │   └── lib_types.rs # Table definitions
│   └── Cargo.toml
│
└── web_app/             # Node.js Demo App
    ├── public/          # HTML/CSS/JS
    ├── server.js        # Express Proxy
    └── package.json
```

---

## 🎥 Demo

![Demo Screenshot](demo.png)

*(Please save your screenshot as `demo.png` in this folder)*

---

## 📜 Supported SQL Subset

The engine supports a strict subset of SQL-92, designed to demonstrate core CRUD capabilities.

| Command | Syntax Example | Notes |
| :--- | :--- | :--- |
| **CREATE** | `CREATE TABLE users ( id INT PRIMARY, name TEXT )` | Supports `INT`, `TEXT`, `BOOL`. `PRIMARY` keyword enforces uniqueness. |
| **INSERT** | `INSERT INTO users VALUES ( 1, "Alice" )` | Values must match column count. |
| **SELECT** | `SELECT * FROM users` | Returns all rows. |
| **JOIN** | `SELECT * FROM t1 JOIN t2 ON t1.id = t2.id` | Inner Join only. |
| **UPDATE** | `UPDATE users SET name = "Bob" WHERE id = 1` | Simple WHERE clause support. |
| **DELETE** | `DELETE FROM users WHERE id = 1` | Rebuilds indexes after deletion. |

---

## ⚠️ Limitations (Intentionally Omitted)

To keep the project scope manageable as a "Mini" RDBMS, the following were intentionally omitted:

1.  **Persistence**: 
    *   **Limitation**: Data is stored in RAM. If you stop the `cargo run` process, all data is lost.
    *   *Reasoning*: Implementing a B-Tree pager and disk serialization would have tripled the codebase size.
2.  **Concurrency / Locking**:
    *   **Limitation**: The engine is single-threaded (encased in a `Mutex`). Only one query runs at a time.
    *   *Reasoning*: Avoids complex deadlock handling logic for a demo.
3.  **Query Optimizer**:
    *   **Limitation**: JOINs are always Nested Loop ($O(N*M)$). No Hash Join or Sort-Merge Join.
    *   *Reasoning*: Optimization theory is outside the scope of a functional prototype.
4.  **Complex WHERE Clauses**:
    *   **Limitation**: Only supports simple equality (`id = 5`). No `AND`, `OR`, `LIKE`, or `< >`.

---

## 🚀 How to Run

### Prerequisites
*   **Rust** (Cargo)
*   **Node.js** (npm)

### Step 1: Start the Database
Open a terminal in `mini-rdbms/db_engine`:
```powershell
cargo run
```
*(Wait until you see `Mini RDBMS running on http://0.0.0.0:8080`)*

### Step 2: Start the Web App
Open a **new** terminal in `mini-rdbms/web_app`:
```powershell
# Fix npm permissions (Windows only)
Set-ExecutionPolicy -Scope Process -ExecutionPolicy Bypass

npm install
npm start
```
*(Wait until you see `Web App running at http://localhost:3000`)*

### Step 3: Use It
Open **[http://localhost:3000](http://localhost:3000)** in your browser.
*   Type a task and hit **Enter** to add it.
*   Click a task to **Mark as Done** (Strikethrough).
*   Click the **Red X** to Delete it.

---

## 🎨 Design Decisions

*   **Rust**: Chosen for memory safety and strict type system, which prevented many potential bugs during the engine implementation.
*   **Axum**: Used instead of raw TCP sockets to simplify parsing HTTP headers, allowing focus on SQL parsing logic.
*   **Glassmorphism UI**: The frontend uses a modern dark aesthetic to show that even a low-level backend project can have a polished presentation.
