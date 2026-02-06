---
marp: true
theme: plato
size: 16:9
paginate: true/
##headingDivider: 2
class: 
  - lead 
##  - invert
backgroundImage: url('../bg-thi.jpg')
transition: slide
---
<style>   
   li:hover {
      background-color: rgba(5, 113, 255, 0.829);
   }
  .sizeBIG {
    font-size: 35pt;
  }
</style>
<script type="module">
  import mermaid from 'https://cdn.jsdelivr.net/npm/mermaid@10/dist/mermaid.esm.min.mjs';
  mermaid.initialize({ startOnLoad: true });
</script>

# 🎨 Topic 3: Pattern Matching - Expressive Control Flow

---

## Pattern Matching Fundamentals

### 🎯 What is Pattern Matching?

Pattern matching is Rust's **control flow construct** that lets you compare a value against a series of patterns and execute code based on which pattern matches.

---

#### The Power of `match` Expression 🔥

```rust
match value {
     pattern1 => code1,
}
```

### 📜 Core Pattern Types

<!-- ```mermaid -->
<div class="mermaid">
graph TD
    A[Patterns] --> B[Literals]
    A --> C[Ranges]
    A --> D[Destructuring]
    A --> E[Guards]
    
    B --> F[1, hello, true]
    C --> G[1..=100, 'a'..='z']
    D --> H[structs, enums, tuples]
    E --> I[if condition]
    
    style H fill:#98FB98
</div>

---

### 🚀 Why Pattern Matching is Revolutionary

| **Traditional if-else** | **Rust Pattern Matching** |
|--------------------------|--------------------------|
| ❌ Verbose | ✅ Concise |
| ❌ Type-specific | ✅ Type-agnostic |
| ❌ Error-prone | ✅ Exhaustive checking |
| ❌ Limited expressiveness | ✅ Rich patterns |

---

#### Pattern Matching Benefits

✅ **Exhaustiveness**: Compiler ensures all cases are handled

✅ **Expressiveness**: Rich pattern language

✅ **Safety**: No missing cases at compile time

✅ **Clarity**: Intent is crystal clear

---

### 💡 Pattern Matching Example

<!-- ```mermaid -->
<div class="mermaid">
graph LR
    subgraph "Input"
        A[HTTP Request]
    end
    
    subgraph "Pattern Matching"
        B{Request Method?}
        B -->|GET| C[Read Data]
        B -->|POST| D[Create Data]
        B -->|PUT| E[Update Data]
        B -->|DELETE| F[Remove Data]
    end
    
    subgraph "Output"
        G[Response]
    end
    
    C --> G
    D --> G
    E --> G
    F --> G
    
    style B fill:#FFB6C1
</div>

---

## Advanced Patterns & Decision Trees

### 🌳 Pattern Hierarchy

```mermaid
flowchart TD
    A[Match Expression] --> B{Pattern Type}
    
    B -->|Literal| C[1, hello, true]
    B -->|Range| D[1..=100, 'a'..='z']
    B -->|Tuple| E[(x, y, z)]
    B -->|Struct| F[Point x, y ]
    B -->|Enum| G[ Some value, None]
    B -->|Reference| H[&value]
    B -->|Wildcard| I[_]
    
    C --> J[✅ Simple Matching]
    D --> J
    E --> K[✅ Destructuring]
    F --> K
    G --> K
    H --> K
    I --> L[✅ Default Case]
    
    style K fill:#90EE90
```

### 🎯 Advanced Pattern Features

#### 1. Tuple Destructuring
```rust
match point {
    (0, 0) => "Origin",
    (x, 0) => format!("On x-axis at {}", x),
    (0, y) => format!("On y-axis at {}", y),
    (x, y) => format!("At ({}, {})", x, y),
}
```

#### 2. Struct Destructuring
```rust
match point {
    Point { x: 0, y } => format!("On y-axis at {}", y),
    Point { x, y: 0 } => format!("On x-axis at {}", x),
    Point { x, y } => format!("At ({}, {})", x, y),
}
```

#### 3. Enum with Data
```rust
match message {
    Message::Quit => "Quitting...",
    Message::Write(text) => format!("Writing: {}", text),
    Message::Move { x, y } => format!("Moving to ({}, {})", x, y),
}
```

#### 4. Guards (Additional Conditions)
```rust
match number {
    x if x < 0 => "Negative",
    x if x == 0 => "Zero", 
    x if x > 100 => "Large positive",
    x => "Small positive",
}
```

### 📊 Pattern Matching Flowchart

```mermaid
graph TD
    A[Value] --> B[First Pattern]
    B --> C{Match?}
    C -->|Yes| D[Execute Code]
    C -->|No| E[Next Pattern]
    E --> F{Match?}
    F -->|Yes| D
    F -->|No| G[Continue...]
    G --> H{All patterns checked?}
    H -->|Yes| I[Compile error if not exhaustive]
    H -->|No| J[Next pattern]
    
    D --> K[Return from match]
    I --> K
    
    style D fill:#98FB98
    style I fill:#ff6b6b
```

### 🔍 Pattern Matching Exhaustiveness

The compiler **forces you to handle all cases**:

```rust
enum Color {
    Red,
    Green,
    Blue,
}

fn describe(color: Color) -> &'static str {
    match color {
        Color::Red => "Red like fire",
        Color::Green => "Green like nature",
        // ❌ Compiler error: missing Color::Blue
    }
}
```

**Exhaustiveness checking prevents runtime errors!**

---

## Sample Code - Pattern Matching Examples

### 🎪 Live Coding Examples

#### Example 1: Basic Literal Matching

```rust
fn main() {
    let number = 42;
    
    match number {
        0 => println!("Zero"),
        1 => println!("One"),
        2 | 3 | 5 | 7 | 11 => println!("Prime!"),
        13..=19 => println!("Teenager"),
        _ => println!("Something else"),
    }
}
```

#### Example 2: Tuple and Struct Destructuring

```rust
struct Point {
    x: i32,
    y: i32,
}

fn describe_point(point: Point) -> String {
    match point {
        Point { x: 0, y: 0 } => "Origin".to_string(),
        Point { x, y: 0 } => format!("On x-axis at {}", x),
        Point { x: 0, y } => format!("On y-axis at {}", y),
        Point { x, y } if x == y => format!("On diagonal at ({}, {})", x, y),
        Point { x, y } => format!("At ({}, {})", x, y),
    }
}

fn main() {
    let p1 = Point { x: 3, y: 0 };
    let p2 = Point { x: 5, y: 5 };
    
    println!("p1: {}", describe_point(p1));
    println!("p2: {}", describe_point(p2));
}
```

#### Example 3: Enum Matching with Data

```rust
enum Message {
    Quit,
    Write(String),
    Move { x: i32, y: i32 },
    ChangeColor(i32, i32, i32),
}

fn process_message(msg: Message) {
    match msg {
        Message::Quit => println!("Goodbye!"),
        Message::Write(text) => println!("Text: {}", text),
        Message::Move { x, y } => println!("Move to ({}, {})", x, y),
        Message::ChangeColor(r, g, b) => println!("Color: RGB({}, {}, {})", r, g, b),
    }
}

fn main() {
    let messages = vec![
        Message::Write("Hello".to_string()),
        Message::Move { x: 10, y: 20 },
        Message::ChangeColor(255, 0, 0),
        Message::Quit,
    ];
    
    for msg in messages {
        process_message(msg);
    }
}
```

#### Example 4: Option and Result Patterns

```rust
fn divide_option(a: f64, b: f64) -> Option<f64> {
    if b == 0.0 {
        None
    } else {
        Some(a / b)
    }
}

fn handle_division_result(result: Option<f64>) {
    match result {
        Some(value) => println!("Result: {:.2}", value),
        None => println!("Cannot divide by zero!"),
    }
}

fn main() {
    handle_division_result(divide_option(10.0, 2.0));
    handle_division_result(divide_option(10.0, 0.0));
}
```

#### Example 5: Advanced Patterns with Guards

```rust
fn classify_number(n: i32) -> &'static str {
    match n {
        0 => "Zero",
        x if x < 0 => "Negative",
        x if x % 2 == 0 => "Even positive",
        x if x.is_prime() => "Odd prime",
        _ => "Odd composite",
    }
}

trait PrimeChecker {
    fn is_prime(&self) -> bool;
}

impl PrimeChecker for i32 {
    fn is_prime(&self) -> bool {
        if *self <= 1 { return false; }
        for i in 2..=*self / 2 {
            if *self % i == 0 { return false; }
        }
        true
    }
}

fn main() {
    let numbers = vec![-5, 0, 2, 4, 7, 9];
    for n in numbers {
        println!("{}: {}", n, classify_number(n));
    }
}
```

**Pattern matching makes control flow both safe and expressive!**

---

## Exercise 1 - Basic Pattern Matching

### 🎯 Exercise: Complete the Pattern Matching Code

#### 📝 Problem Statement

Complete the following pattern matching functions to handle various data types:

```rust
#[derive(Debug)]
enum Status {
    Pending,
    InProgress,
    Completed,
    Failed(String),
}

struct Point {
    x: i32,
    y: i32,
}

fn main() {
    let status = Status::InProgress;
    println!("Status: {}", describe_status(&status));
    
    let points = vec![
        Point { x: 0, y: 0 },
        Point { x: 3, y: 0 },
        Point { x: 0, y: 4 },
        Point { x: 2, y: 2 },
        Point { x: 5, y: 3 },
    ];
    
    for point in points {
        println!("Point ({}, {}): {}", point.x, point.y, classify_point(&point));
    }
    
    // Test numbers
    let numbers = vec![-2, 0, 1, 7, 8, 15, 25];
    for n in numbers {
        println!("{}: {}", n, categorize_number(n));
    }
}

// TODO: Implement this function
fn describe_status(status: &Status) -> String {
    match status {
        // Handle all Status variants:
        // Pending -> "Waiting to start"
        // InProgress -> "Working on it"
        // Completed -> "All done!"
        // Failed(error) -> "Failed with: [error message]"
    }
}

// TODO: Implement this function
fn classify_point(point: &Point) -> String {
    match point {
        // Handle all cases:
        // (0, 0) -> "Origin"
        // (x, 0) -> "On x-axis at x"
        // (0, y) -> "On y-axis at y"
        // (x, y) where x == y -> "On diagonal at (x, y)"
        // (x, y) -> "At coordinate (x, y)"
    }
}

// TODO: Implement this function
fn categorize_number(n: i32) -> String {
    match n {
        // Handle all cases:
        // 0 -> "Zero"
        // 1, 3, 5, 7 -> "Small prime"
        // 2, 4, 6, 8 -> "Small even"
        // 9..=20 -> "Medium"
        // > 20 -> "Large"
        // < 0 -> "Negative"
    }
}
```

#### 🎯 Learning Objectives

✅ Practice **literal and range patterns**

✅ Use **struct destructuring** in matches

✅ Implement **guard conditions**

✅ Handle **enum variants** with data

#### 💡 Hints

- Use `|` for multiple patterns
- Use `..=` for inclusive ranges
- Use `if` conditions as guards
- Remember to handle all cases for exhaustiveness

#### 🚀 Challenge Requirements

1. All functions should **compile without warnings**
2. Functions should **handle all possible inputs**
3. Output should be **descriptive and clear**
4. No **unreachable patterns** allowed

> **Think about all possible cases each function might encounter!**

---

## Exercise 1 Solution

### ✅ Solution: Complete Pattern Matching Implementation

#### 🔧 Fixed Code

```rust
#[derive(Debug)]
enum Status {
    Pending,
    InProgress,
    Completed,
    Failed(String),
}

struct Point {
    x: i32,
    y: i32,
}

fn main() {
    let status = Status::InProgress;
    println!("Status: {}", describe_status(&status));
    
    let points = vec![
        Point { x: 0, y: 0 },
        Point { x: 3, y: 0 },
        Point { x: 0, y: 4 },
        Point { x: 2, y: 2 },
        Point { x: 5, y: 3 },
    ];
    
    for point in points {
        println!("Point ({}, {}): {}", point.x, point.y, classify_point(&point));
    }
    
    let numbers = vec![-2, 0, 1, 7, 8, 15, 25];
    for n in numbers {
        println!("{}: {}", n, categorize_number(n));
    }
}

fn describe_status(status: &Status) -> String {
    match status {
        Status::Pending => "Waiting to start".to_string(),
        Status::InProgress => "Working on it".to_string(),
        Status::Completed => "All done!".to_string(),
        Status::Failed(error) => format!("Failed with: {}", error),
    }
}

fn classify_point(point: &Point) -> String {
    match point {
        Point { x: 0, y: 0 } => "Origin".to_string(),
        Point { x, y: 0 } => format!("On x-axis at {}", x),
        Point { x: 0, y } => format!("On y-axis at {}", y),
        Point { x, y } if x == y => format!("On diagonal at ({}, {})", x, y),
        Point { x, y } => format!("At coordinate ({}, {})", x, y),
    }
}

fn categorize_number(n: i32) -> String {
    match n {
        0 => "Zero".to_string(),
        1 | 3 | 5 | 7 => "Small prime".to_string(),
        2 | 4 | 6 | 8 => "Small even".to_string(),
        9..=20 => "Medium".to_string(),
        n if n < 0 => "Negative".to_string(),
        _ => "Large".to_string(),
    }
}
```

#### 🧠 Key Concepts Explained

1. **Enum Matching with Data**:
   ```rust
   Status::Failed(error) => format!("Failed with: {}", error),
   ```
   - **Destructures** the enum variant and extracts the inner data
   - `error` becomes a variable containing the error message

2. **Struct Field Patterns**:
   ```rust
   Point { x, y: 0 } => format!("On x-axis at {}", x),
   ```
   - **Matches specific field values** (`y: 0`)
   - **Binds** other fields to variables (`x`)

3. **Guard Conditions**:
   ```rust
   Point { x, y } if x == y => format!("On diagonal at ({}, {})", x, y),
   ```
   - `if` adds **additional conditions** to the pattern
   - Evaluated **after** the basic pattern matches

4. **Multiple Patterns**:
   ```rust
   1 | 3 | 5 | 7 => "Small prime".to_string(),
   ```
   - `|` combines multiple patterns that execute the same code

#### 💡 Why This Solution Works

```mermaid
graph TD
    A[Input] --> B{Pattern Matching}
    
    B --> C[Literal Patterns]
    B --> D[Struct Patterns]
    B --> E[Guard Conditions]
    
    C --> F[Numbers: 0, 1 3 5 7, 2 4 6 8, 9..=20]
    D --> G[Point fields: x, y combinations]
    E --> H[Additional checks: x == y, n < 0]
    
    F --> I[✅ All cases covered]
    G --> I
    H --> I
    
    style I fill:#90EE90
```

- **Exhaustive**: Every possible input is handled
- **Specific to General**: More specific patterns come first
- **Clean Logic**: Each case has clear intent
- **Type Safety**: Compiler guarantees all cases are covered

#### 🚀 Pattern Matching Best Practices

| Pattern Type | Use Case | Example |
|--------------|-----------|---------|
| **Literal** | Fixed values | `0`, `"hello"` |
| **Range** | Continuous ranges | `1..=100` |
| **Struct** | Custom data types | `Point { x, y }` |
| **Guard** | Additional conditions | `x if x > 0` |
| **Wildcard** | Default case | `_` |

---

### 🚀 Proposed Exercises

#### A: Expression Parser

```rust
#[derive(Debug)]
enum Expr {
    Number(i32),
    Add(Box<Expr>, Box<Expr>),
    Multiply(Box<Expr>, Box<Expr>),
    Variable(String),
}

fn eval(expr: &Expr, vars: &HashMap<String, i32>) -> Option<i32> {
    // Evaluate expressions with variable substitution
}
```

#### B: State Machine

```rust
enum State {
    Idle,
    Connecting { attempts: u32 },
    Connected { session_id: String },
    Error { message: String },
}

fn process_event(state: State, event: Event) -> State {
    // State machine with pattern matching
}
```

#### C: Configuration Parser

```rust
enum ConfigValue {
    String(String),
    Integer(i64),
    Float(f64),
    Boolean(bool),
    List(Vec<ConfigValue>),
    Nested(HashMap<String, ConfigValue>),
}

fn extract_config(config: &ConfigValue, path: &str) -> Option<&ConfigValue> {
    // Extract nested configuration by dot-separated path
}
```

> **🎓 Next Topic**: Enums - Custom Data Types with Pattern Matching

---

## 🎓 Summary: Pattern Matching Mastery

✅ **Match Expressions**: Comprehensive control flow with exhaustiveness checking
✅ **Pattern Types**: Literals, ranges, tuples, structs, enums, references
✅ **Destructuring**: Extract data from complex types
✅ **Guards**: Additional conditions with `if`


**Pattern matching makes Rust control flow both safe and incredibly expressive!** 🦀