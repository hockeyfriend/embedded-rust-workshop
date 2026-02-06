# 🏷️ Enums - Custom Data Types

---

## Enum Fundamentals

### 🎯 What are Enums?

Enums (enumerations) allow you to **define a type by enumerating its possible variants**. Rust's enums are far more powerful than those in most languages.

#### Basic Enum Syntax 🏗️

```rust
enum IpAddress {
    V4(u8, u8, u8, u8),
    V6(String),
}
```

### 📜 Types of Enum Variants

```mermaid
graph TD
    A[Enum Variants] --> B[Unit Variants]
    A --> C[Tuple Variants]
    A --> D[Struct Variants]
    A --> E[Discriminants]
    
    B --> F[No data: None, Pending]
    C --> G[Anonymous data: Some<T>, Result]
    D --> H[Named fields: Message::Move  x, y ]
    E --> I[Integer values: Color::Red = 0]
    
    style H fill:#98FB98
```

### 🚀 Why Enums Are Revolutionary

| **Traditional Approach** | **Rust Enum Approach** |
|-------------------------|-----------------------|
| ❌ Magic numbers | ✅ Type-safe variants |
| ❌ Separate data structures | ✅ Data attached to variants |
| ❌ Runtime errors | ✅ Compile-time checking |
| ❌ No exhaustiveness | ✅ Pattern matching guarantees |

### 💡 Enum Examples

#### Network Communication
```rust
enum Message {
    Quit,
    Write(String),
    Move { x: i32, y: i32 },
    ChangeColor(i32, i32, i32),
}
```

#### Application State
```rust
enum AppState {
    Loading,
    Ready { user_data: UserData },
    Error { code: u32, message: String },
}
```

### 🎯 Key Benefits

✅ **Type Safety**: Impossible to have invalid states

✅ **Expressiveness**: Rich data attached to variants

✅ **Pattern Matching**: Perfect for exhaustive handling

✅ **Memory Efficiency**: Only stores data for current variant


---

## Standard Library Enums & Memory

### 🔑 Key Library Enums

#### Option<T> - Handling Absence
```rust
enum Option<T> {
    None,           // No value
    Some(T),        // Has a value
}
```

#### Result<T, E> - Handling Errors
```rust
enum Result<T, E> {
    Ok(T),          // Success with value
    Err(E),         // Error with error info
}
```

### 🧠 Memory Layout

```mermaid
graph TB
    subgraph "Memory Representation"
        A[Discriminant] --> B{Variant Type}
        
        B -->|Unit| C[Just discriminant]
        B -->|Tuple| D[Discriminant + data]
        B -->|Struct| E[Discriminant + fields]
        
        style C fill:#FFB6C1
        style D fill:#98FB98
        style E fill:#98FB98
    end
    
    subgraph "Examples"
        F[Option::None] --> G[1 byte]
        H[Some<42>] --> I[8 bytes: tag + i32]
        J[Message::Write<text>] --> K[Tag + String]
    end
```

### 📊 Enum Size Optimization

```rust
// Smallest possible size
enum Small {
    A,    // 0
    B,     // 1  
    C,     // 2
} // 1 byte - fits in u8

// With data
enum WithData {
    NoData,        // 1 byte tag
    HasData(u32),  // 5 bytes: 1 tag + 4 data
} // 8 bytes with alignment

// Complex enum
enum Complex {
    Unit,
    Tuple(String),
    Struct { x: i32, y: i32 },
} // 24 bytes: largest variant determines size
```

### 🔄 Enum Conversion Methods

#### From Primitives to Enums
```rust
#[derive(Debug)]
enum Status {
    Pending = 0,
    InProgress = 1,
    Completed = 2,
}

// From integer to enum
let status = match user_input {
    0 => Status::Pending,
    1 => Status::InProgress,
    2 => Status::Completed,
    _ => Status::Pending,
};
```

#### From Enums to Strings
```rust
impl Status {
    fn as_string(&self) -> &'static str {
        match self {
            Status::Pending => "Pending",
            Status::InProgress => "In Progress", 
            Status::Completed => "Completed",
        }
    }
}
```

### 💡 Pattern Matching Benefits

```mermaid
flowchart TD
    A[Match Enum] --> B{Exhaustive?}
    B -->|Yes| C[✅ All cases handled]
    B -->|No| D[❌ Compile error]
    
    C --> E[Type-safe code]
    D --> F[Must add missing cases]
    
    style C fill:#90EE90
    style D fill:#ff6b6b
```

> **Enums make invalid states unrepresentable and force you to handle all cases!**

---

## Sample Code - Enums in Action

### 🎪 Live Coding Examples

#### Example 1: Basic Enum Definition

```rust
#[derive(Debug)]
enum IpAddress {
    V4(u8, u8, u8, u8),
    V6(String),
}

fn main() {
    let home = IpAddress::V4(127, 0, 0, 1);
    let loopback = IpAddress::V6(String::from("::1"));
    
    println!("Home IP: {:?}", home);
    println!("Loopback: {:?}", loopback);
    
    display_ip(&home);
    display_ip(&loopback);
}

fn display_ip(ip: &IpAddress) {
    match ip {
        IpAddress::V4(a, b, c, d) => {
            println!("IPv4: {}.{}.{}.{}", a, b, c, d);
        }
        IpAddress::V6(address) => {
            println!("IPv6: {}", address);
        }
    }
}
```

#### Example 2: Option for Safe Operations

```rust
fn main() {
    let numbers = vec![10, 20, 30];
    
    // Safe access with Option
    let first = get_first(&numbers);
    match first {
        Some(value) => println!("First: {}", value),
        None => println!("No elements"),
    }
    
    // Chaining operations
    let doubled = get_first(&numbers)
        .map(|n| n * 2)
        .filter(|&n| n > 15)
        .unwrap_or(0);
    println!("Danged result: {}", doubled);
}

fn get_first(vec: &Vec<i32>) -> Option<i32> {
    if vec.is_empty() {
        None
    } else {
        Some(vec[0])
    }
}
```

#### Example 3: Result for Error Handling

```rust
use std::fs;
use std::io;

fn read_file_content(path: &str) -> Result<String, io::Error> {
    fs::read_to_string(path)
}

fn main() {
    let result = read_file_content("config.txt");
    
    match result {
        Ok(content) => println!("File content: {}", content),
        Err(error) => println!("Error reading file: {}", error),
    }
    
    // Alternative with unwrap_or
    let content = read_file_content("config.txt")
        .unwrap_or_else(|_| String::from("Default config"));
    println!("Content: {}", content);
}
```


#### Example 5: Custom Enum with Methods

```rust
#[derive(Debug, PartialEq)]
enum TrafficLight {
    Red,
    Yellow,
    Green,
}

impl TrafficLight {
    fn duration(&self) -> u32 {
        match self {
            TrafficLight::Red => 30,
            TrafficLight::Yellow => 5,
            TrafficLight::Green => 45,
        }
    }
    
    fn next(&self) -> TrafficLight {
        match self {
            TrafficLight::Red => TrafficLight::Green,
            TrafficLight::Yellow => TrafficLight::Red,
            TrafficLight::Green => TrafficLight::Yellow,
        }
    }
    
    fn is_safe_to_cross(&self) -> bool {
        matches!(self, TrafficLight::Green)
    }
}

fn main() {
    let light = TrafficLight::Green;
    println!("Light: {:?}, Duration: {}s", light, light.duration());
    println!("Safe to cross: {}", light.is_safe_to_cross());
    println!("Next light: {:?}", light.next());
}
```

**Enums provide type-safe ways to model all possible states of your system!**

---

## Exercise 1 - Basic Enum Implementation

### 🎯 Exercise: Create Custom Enum System

#### 📝 Problem Statement

Complete the following **task management system** using enums:

```rust
#[derive(Debug, PartialEq)]
enum TaskStatus {
    // TODO: Define variants:
    // - NotStarted (no data)
    // - InProgress (with assigned person as String)
    // - Completed (with completion date as String)
    // - Failed (with error message as String)
}

#[derive(Debug)]
enum Priority {
    // TODO: Define variants:
    // - Low
    // - Medium  
    // - High (with urgency level as u8, 1-10)
}

#[derive(Debug)]
struct Task {
    id: u32,
    title: String,
    status: TaskStatus,
    priority: Priority,
}

impl Task {
    // TODO: Implement methods
    fn new(id: u32, title: String) -> Self {
        Task {
            id,
            title,
            status: TaskStatus::NotStarted,
            priority: Priority::Medium,
        }
    }
    
    fn can_be_started(&self) -> bool {
        // Return true if task can be started
        false // Placeholder
    }
    
    fn get_urgency(&self) -> u8 {
        // Return urgency level (0 for low/medium priority)
        0 // Placeholder
    }
    
    fn describe(&self) -> String {
        // Return human-readable description
        String::new() // Placeholder
    }
}

fn main() {
    let mut task1 = Task::new(1, "Write documentation".to_string());
    let task2 = Task::new(2, "Fix critical bug".to_string());
    
    println!("Task1: {}", task1.describe());
    println!("Can be started: {}", task1.can_be_started());
    println!("Urgency: {}", task1.get_urgency());
    
    // Test priority operations
    let urgent_task = Task {
        id: 3,
        title: "Server down".to_string(),
        status: TaskStatus::InProgress("Alice".to_string()),
        priority: Priority::High(9),
    };
    
    println!("Urgent task: {}", urgent_task.describe());
    println!("Urgency: {}", urgent_task.get_urgency());
}
```

#### 🎯 Learning Objectives

✅ Define **custom enums** with different variant types
✅ Implement **methods on enums**
✅ Use **pattern matching** with enum data
✅ Handle **enum variants** in structs

#### 💡 Hints

- Use `#[derive(Debug, PartialEq)]` for enums
- Implement methods using `match self` or `matches!` macro
- Consider which variants should store data vs. be unit types
- Remember to handle all cases in matches

#### 🚀 Challenge Requirements

1. Define all **enum variants** correctly
2. Implement all **struct methods** to work with enums
3. Methods should **handle all enum states**
4. Output should be **descriptive and informative**

> **Think about real-world task management scenarios while implementing!**

---

## Exercise 1 Solution

### ✅ Solution: Complete Task Management System

#### 🔧 Fixed Code

```rust
#[derive(Debug, PartialEq)]
enum TaskStatus {
    NotStarted,
    InProgress(String),      // assigned person
    Completed(String),       // completion date
    Failed(String),         // error message
}

#[derive(Debug, PartialEq)]
enum Priority {
    Low,
    Medium,
    High(u8),              // urgency level 1-10
}

#[derive(Debug)]
struct Task {
    id: u32,
    title: String,
    status: TaskStatus,
    priority: Priority,
}

impl Task {
    fn new(id: u32, title: String) -> Self {
        Task {
            id,
            title,
            status: TaskStatus::NotStarted,
            priority: Priority::Medium,
        }
    }
    
    fn can_be_started(&self) -> bool {
        matches!(self.status, TaskStatus::NotStarted | TaskStatus::Failed(_))
    }
    
    fn get_urgency(&self) -> u8 {
        match self.priority {
            Priority::Low => 0,
            Priority::Medium => 0,
            Priority::High(urgency) => urgency,
        }
    }
    
    fn describe(&self) -> String {
        format!(
            "Task {}: '{}' (ID: {}) - {} - Priority: {:?}",
            self.id,
            self.title,
            self.status_description(),
            self.priority
        )
    }
}

impl TaskStatus {
    fn status_description(&self) -> &'static str {
        match self {
            TaskStatus::NotStarted => "Not Started",
            TaskStatus::InProgress(person) => &format!("In Progress ({})", person),
            TaskStatus::Completed(date) => &format!("Completed ({})", date),
            TaskStatus::Failed(error) => &format!("Failed ({})", error),
        }
    }
}

fn main() {
    let mut task1 = Task::new(1, "Write documentation".to_string());
    let task2 = Task::new(2, "Fix critical bug".to_string());
    
    println!("Task1: {}", task1.describe());
    println!("Can be started: {}", task1.can_be_started());
    println!("Urgency: {}", task1.get_urgency());
    
    let urgent_task = Task {
        id: 3,
        title: "Server down".to_string(),
        status: TaskStatus::InProgress("Alice".to_string()),
        priority: Priority::High(9),
    };
    
    println!("Urgent task: {}", urgent_task.describe());
    println!("Urgency: {}", urgent_task.get_urgency());
}
```

#### 🧠 Key Concepts Explained

1. **Enum Variant Types**:
   ```rust
   InProgress(String),    // Tuple variant with data
   High(u8),           // Tuple variant with numeric data
   ```
   - **Unit variants**: No associated data
   - **Tuple variants**: Anonymous data fields
   - **Data is part of the variant definition**

2. **Pattern Matching in Methods**:
   ```rust
   matches!(self.status, TaskStatus::NotStarted | TaskStatus::Failed(_))
   ```
   - `matches!` macro for **concise pattern matching**
   - `|` for **multiple patterns** with same handling

3. **Enum Data Access**:
   ```rust
   High(urgency) => urgency,  // Extract data from variant
   ```
   - **Destructuring** to access variant data
   - **Variables** created from pattern matches

4. **Method Implementation**:
   ```rust
   impl TaskStatus {
       fn status_description(&self) -> &'static str {
           match self { /* handle all variants */ }
       }
   }
   ```
   - **Associated methods** for enum behavior
   - Can **add functionality** beyond basic matching

#### 💡 Why This Solution Works

```mermaid
graph TD
    A[Task Struct] --> B[TaskStatus Enum]
    A --> C[Priority Enum]
    
    B --> D[NotStarted]
    B --> E[InProgress]
    B --> F[Completed]
    B --> G[Failed]
    
    C --> H[Low]
    C --> I[Medium]
    C --> J[High<u8>]
    
    D --> K[✅ Can be started]
    E --> L[❌ Cannot be started]
    F --> L
    G --> K
    
    style K fill:#90EE90
    style L fill:#ff6b6b
```

- **Type Safety**: All possible states are explicitly defined
- **Data Attached**: Relevant data travels with variants
- **Comprehensive Methods**: All enum variants are handled
- **Clear Logic**: Business rules are easy to understand

#### 🚀 Enum Design Patterns

| Pattern | Use Case | Example |
|----------|-----------|---------|
| **State Machine** | Application states | `AppState::Loading`, `AppState::Ready` |
| **Result Handling** | Operation outcomes | `Result<T, ErrorType>` |
| **Configuration** | Settings with types | `Config::String`, `Config::Number` |
| **Event Types** | System events | `Event::Click`, `Event::Key` |

---

### 🚀 Proposed Exercises

#### A: Expression Tree Enum

```rust
#[derive(Debug)]
enum Expr {
    Number(i32),
    Variable(String),
    Add(Box<Expr>, Box<Expr>),
    Multiply(Box<Expr>, Box<Expr>),
    Function(String, Vec<Expr>),
}

impl Expr {
    fn eval(&self, vars: &HashMap<String, i32>) -> Option<i32> {
        // Evaluate expression with variable substitution
    }
    
    fn simplify(&self) -> Expr {
        // Simplify expression (e.g., 0 * x -> 0)
    }
}
```

#### B: Game State Machine

```rust
enum GameState {
    Menu { selected: usize },
    Playing { score: u32, lives: u8 },
    Paused { previous_state: Box<GameState> },
    GameOver { final_score: u32, high_score: bool },
}

impl GameState {
    fn handle_input(&self, input: Input) -> GameState {
        // State machine with transitions
    }
    
    fn render(&self) {
        // Render current state
    }
}
```

> **🎓 Next Topic**: Error Handling - Robust Result and Option Usage

---

## 🎓 Summary: Enum Mastery

✅ **Custom Variants**: Unit, tuple, and struct variants with data

✅ **Standard Library**: Option<T> and Result<T, E> for safety

✅ **Pattern Matching**: Exhaustive handling with compile-time guarantees  

✅ **Methods**: Behavior attached to enum types

✅ **Memory Efficiency**: Optimized layout based on largest variant

**Enums make your type system expressive and your code impossible to get wrong!** 🦀